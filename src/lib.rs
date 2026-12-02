//! An mdbook backend for generating LaTeX and PDF documents.

pub mod config;
pub mod convert;

use anyhow::{bail, Context, Result};
use config::LatexConfig;
use convert::{chapter_label, escape, normalize_path, ChapterOptions};
use mdbook_renderer::book::BookItem;
use mdbook_renderer::RenderContext;
use std::fs;
use std::path::{Path, PathBuf};

/// Marker in the template after which the book's content is inserted.
const BEGIN_MARKER: &str = "%% mdbook-latex begin";

/// Image formats XeTeX can include directly.
const SUPPORTED_IMAGES: [&str; 4] = ["png", "jpg", "jpeg", "pdf"];

/// Renders the book described by `ctx` according to its `[output.latex]`
/// configuration.
pub fn render(ctx: &RenderContext) -> Result<()> {
    let cfg: LatexConfig = ctx
        .config
        .get("output.latex")
        .context("invalid [output.latex] configuration")?
        .unwrap_or_default();

    fs::create_dir_all(&ctx.destination)
        .with_context(|| format!("couldn't create {}", ctx.destination.display()))?;

    let title = ctx
        .config
        .book
        .title
        .clone()
        .unwrap_or_else(|| "book".to_string());
    let stem = file_stem(&title);

    if cfg.markdown {
        let markdown = book_markdown(ctx, &cfg);
        write(&ctx.destination.join(format!("{stem}.md")), &markdown)?;
    }

    if !cfg.latex && !cfg.pdf {
        return Ok(());
    }

    let tex = book_tex(ctx, &cfg, &title)?;
    let tex_path = ctx.destination.join(format!("{stem}.tex"));
    if cfg.latex {
        write(&tex_path, &tex)?;
    }

    if cfg.pdf {
        pdf::write(&tex, &ctx.destination, &stem)?;
    }

    Ok(())
}

/// Builds the complete LaTeX document for the book.
pub fn book_tex(ctx: &RenderContext, cfg: &LatexConfig, title: &str) -> Result<String> {
    let template = match &cfg.custom_template {
        Some(path) => {
            let path = ctx.root.join(path);
            fs::read_to_string(&path)
                .with_context(|| format!("couldn't read custom template {}", path.display()))?
        }
        None => include_str!("template.tex").to_string(),
    };

    let authors = ctx
        .config
        .book
        .authors
        .iter()
        .map(|a| escape(a))
        .collect::<Vec<_>>()
        .join(r" \and ");
    let date = cfg.date.as_deref().unwrap_or("");

    let mut doc = template
        .replace(r"\title{}", &format!("\\title{{{}}}", escape(title)))
        .replace(r"\author{}", &format!("\\author{{{}}}", authors))
        .replace(r"\date{}", &format!("\\date{{{}}}", date));

    let body = book_body(ctx, cfg);
    let pos = match doc.find(BEGIN_MARKER) {
        Some(pos) => pos + BEGIN_MARKER.len(),
        None => match doc.find(r"\end{document}") {
            Some(pos) => pos,
            None => {
                bail!("the template has neither a `{BEGIN_MARKER}` line nor `\\end{{document}}`")
            }
        },
    };
    doc.insert_str(pos, &format!("\n{body}\n"));
    Ok(doc)
}

/// Converts every chapter of the book to LaTeX.
fn book_body(ctx: &RenderContext, cfg: &LatexConfig) -> String {
    let src_dir = ctx.source_dir();
    let mut body = String::new();

    for item in ctx.book.iter() {
        match item {
            BookItem::PartTitle(title) => {
                body.push_str(&format!("\n\\part{{{}}}\n", escape(title)));
            }
            BookItem::Chapter(ch) => {
                let Some(path) = &ch.path else {
                    continue; // Draft chapter: no content.
                };
                if cfg.ignores.contains(&ch.name) {
                    continue;
                }

                let resolve = |url: &str| resolve_image(url, path, &src_dir, &ctx.destination);
                let opts = ChapterOptions {
                    // Top-level chapters start at \section; each level of
                    // nesting pushes headings one level further down.
                    heading_offset: ch.parent_names.len(),
                    chapter_path: Some(path),
                    resolve_image: &resolve,
                };
                body.push_str(&format!(
                    "\n%% Chapter: {}\n\\phantomsection\\label{{{}}}\n",
                    path.display(),
                    chapter_label(path)
                ));
                body.push_str(&convert::markdown_to_tex(&ch.content, &opts));
            }
            BookItem::Separator => {}
        }
    }

    body
}

/// Joins all chapters into one markdown document.
fn book_markdown(ctx: &RenderContext, cfg: &LatexConfig) -> String {
    ctx.book
        .iter()
        .filter_map(|item| match item {
            BookItem::Chapter(ch) if ch.path.is_some() && !cfg.ignores.contains(&ch.name) => {
                Some(ch.content.trim_end())
            }
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Copies a chapter's image into `<destination>/images/` and returns the
/// path to give to `\includegraphics`, or `None` if it can't be included.
fn resolve_image(url: &str, chapter: &Path, src_dir: &Path, destination: &Path) -> Option<String> {
    if url.contains("://") || url.starts_with("data:") {
        log::warn!("skipping remote image {url}: only local images are supported");
        return None;
    }
    let url = url.split(['?', '#']).next().unwrap_or(url);
    let rel = if let Some(abs) = url.strip_prefix('/') {
        normalize_path(Path::new(abs))
    } else {
        normalize_path(&chapter.parent().unwrap_or(Path::new("")).join(url))
    };

    let ext = rel
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    if !SUPPORTED_IMAGES.contains(&ext.as_str()) {
        log::warn!(
            "skipping image {} in {}: .{ext} images aren't supported (use PNG, JPEG or PDF)",
            rel.display(),
            chapter.display()
        );
        return None;
    }

    let source = src_dir.join(&rel);
    if !source.is_file() {
        log::warn!(
            "image {} referenced in {} not found",
            source.display(),
            chapter.display()
        );
        return None;
    }

    // Keep TeX away from spaces and special characters in file names.
    let safe: PathBuf = rel
        .components()
        .map(|c| {
            c.as_os_str()
                .to_string_lossy()
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() || "._-".contains(c) {
                        c
                    } else {
                        '_'
                    }
                })
                .collect::<String>()
        })
        .collect();
    let target_rel = Path::new("images").join(safe);
    let target = destination.join(&target_rel);

    let copied = target
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::copy(&source, &target));
    if let Err(e) = copied {
        log::warn!(
            "couldn't copy image {} to {}: {e}",
            source.display(),
            target.display()
        );
        return None;
    }

    Some(target_rel.to_string_lossy().replace('\\', "/"))
}

/// Turns the book title into a file name.
fn file_stem(title: &str) -> String {
    let stem: String = title
        .chars()
        .map(|c| {
            if c == '/' || c == '\\' || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    let stem = stem.trim().to_string();
    if stem.is_empty() {
        "book".to_string()
    } else {
        stem
    }
}

fn write(path: &Path, data: &str) -> Result<()> {
    fs::write(path, data).with_context(|| format!("couldn't write {}", path.display()))?;
    log::info!("wrote {}", path.display());
    Ok(())
}

#[cfg(feature = "pdf")]
mod pdf {
    use anyhow::{anyhow, Context, Result};
    use std::path::Path;
    use std::time::{Duration, SystemTime};
    use tectonic::config::PersistentConfig;
    use tectonic::driver::{OutputFormat, ProcessingSessionBuilder};
    use tectonic::status::termcolor::TermcolorStatusBackend;
    use tectonic::status::ChatterLevel;

    /// Typesets `tex` with the embedded Tectonic engine, writing
    /// `<dir>/<stem>.pdf`. Images are looked up relative to `dir`.
    pub fn write(tex: &str, dir: &Path, stem: &str) -> Result<()> {
        log::info!(
            "typesetting {stem}.pdf with Tectonic (the first run downloads TeX support files)"
        );
        let mut status = TermcolorStatusBackend::new(ChatterLevel::Minimal);

        let config = PersistentConfig::open(false).map_err(|e| anyhow!("{e}"))?;
        let bundle = config.default_bundle(false).map_err(|e| anyhow!("{e}"))?;
        let format_cache = config.format_cache_path().map_err(|e| anyhow!("{e}"))?;

        let mut builder = ProcessingSessionBuilder::default();
        builder
            .bundle(bundle)
            .primary_input_buffer(tex.as_bytes())
            .tex_input_name(&format!("{stem}.tex"))
            .filesystem_root(dir)
            .output_dir(dir)
            .format_name("latex")
            .format_cache_path(format_cache)
            .keep_logs(false)
            .keep_intermediates(false)
            .print_stdout(false)
            .output_format(OutputFormat::Pdf)
            // Without this, Tectonic dates the document 1 January 1970
            // and `\today` prints the wrong date.
            .build_date(build_date());

        let mut session = builder
            .create(&mut status)
            .map_err(|e| anyhow!("{e}"))
            .context("couldn't start Tectonic")?;
        session
            .run(&mut status)
            .map_err(|e| anyhow!("{e}"))
            .context(
                "Tectonic failed to typeset the book; set `latex = true` and inspect the .tex file",
            )?;

        log::info!("wrote {}", dir.join(format!("{stem}.pdf")).display());
        Ok(())
    }

    /// The document's build date: `SOURCE_DATE_EPOCH` if set (for
    /// reproducible builds), otherwise now.
    fn build_date() -> SystemTime {
        match std::env::var("SOURCE_DATE_EPOCH") {
            Ok(s) => match s.trim().parse::<u64>() {
                Ok(secs) => SystemTime::UNIX_EPOCH + Duration::from_secs(secs),
                Err(_) => {
                    log::warn!("ignoring invalid SOURCE_DATE_EPOCH {s:?}");
                    SystemTime::now()
                }
            },
            Err(_) => SystemTime::now(),
        }
    }
}

#[cfg(not(feature = "pdf"))]
mod pdf {
    use anyhow::{bail, Result};
    use std::path::Path;

    pub fn write(_tex: &str, _dir: &Path, _stem: &str) -> Result<()> {
        bail!(
            "mdbook-latex was built without the `pdf` feature; set `pdf = false` and \
             compile the .tex file with xelatex, or reinstall with the default features"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mdbook_renderer::book::{Book, Chapter};
    use mdbook_renderer::config::Config;

    #[test]
    fn renders_book_to_tex_with_images() {
        let root = tempfile::tempdir().unwrap();
        let src = root.path().join("src");
        fs::create_dir_all(src.join("chap")).unwrap();
        fs::write(src.join("chap/my pic.png"), b"png").unwrap();

        let mut book = Book::new();
        let mut parent = Chapter::new(
            "Intro",
            "# Intro\n\nSee [b](chap/b.md).".into(),
            "intro.md",
            vec![],
        );
        parent.sub_items.push(BookItem::Chapter(Chapter::new(
            "B",
            // No trailing newline (issue #4).
            "# B\n\n![pic](<./my pic.png>)\n\n## End".into(),
            "chap/b.md",
            vec!["Intro".into()],
        )));
        book.push_item(BookItem::PartTitle("Part & One".into()));
        book.push_item(parent);

        let mut config = Config::default();
        config.book.title = Some("My_Book".into());
        config.book.authors = vec!["A".into(), "B".into()];
        let dest = root.path().join("book");
        let ctx = RenderContext::new(root.path(), book, config, &dest);

        render(&ctx).unwrap();

        let tex = fs::read_to_string(dest.join("My_Book.tex")).unwrap();
        assert!(tex.contains(r"\title{My\_Book}"), "{tex}");
        assert!(tex.contains(r"\author{A \and B}"), "{tex}");
        assert!(tex.contains(r"\date{\today}"), "{tex}");
        assert!(tex.contains(r"\part{Part \& One}"), "{tex}");
        assert!(tex.contains("\\section{Intro}"), "{tex}");
        assert!(tex.contains(r"\hyperref[chapter:chap/b.md]{b}"), "{tex}");
        assert!(
            tex.contains("\\label{chapter:chap/b.md}\n\\subsection{B}"),
            "{tex}"
        );
        assert!(
            tex.contains("\\subsubsection{End}\n\\label{chapter:chap/b.md:end}\n"),
            "{tex}"
        );
        assert!(tex.contains("{images/chap/my_pic.png}"), "{tex}");
        assert!(dest.join("images/chap/my_pic.png").is_file());
    }
}
