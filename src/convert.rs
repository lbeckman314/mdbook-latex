//! Markdown to LaTeX conversion.
//!
//! This is a descendant of the `md2tex` crate, vendored here so that the
//! converter can evolve together with the mdbook backend. Each chapter is
//! converted on its own (see issue #12), which keeps heading levels correct
//! for nested chapters and stops a malformed chapter from bleeding into the
//! next one (issue #4).

use pulldown_cmark::{
    Alignment, CodeBlockKind, Event, HeadingLevel, LinkType, Options, Parser, Tag, TagEnd,
};
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};

/// Sectioning commands available in the default `article` template, from
/// the outermost to the innermost.
const SECTIONS: [&str; 5] = [
    "section",
    "subsection",
    "subsubsection",
    "paragraph",
    "subparagraph",
];

/// Markdown extensions that are enabled when parsing a chapter.
///
/// This mirrors the extensions mdbook's HTML renderer enables, minus smart
/// punctuation (which would only introduce unicode quotes for TeX to choke on).
pub fn parser_options() -> Options {
    Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_HEADING_ATTRIBUTES
}

/// Settings for converting one chapter.
pub struct ChapterOptions<'a> {
    /// How many levels to push headings down by. `0` turns `#` into
    /// `\section`, `1` turns it into `\subsection`, and so on.
    pub heading_offset: usize,
    /// The chapter's path relative to the book's `src` directory. Relative
    /// links are resolved against it.
    pub chapter_path: Option<&'a Path>,
    /// Maps an image URL (as written in the markdown) to the path that should
    /// be passed to `\includegraphics`, or `None` if the image can't be used.
    pub resolve_image: &'a dyn Fn(&str) -> Option<String>,
}

impl Default for ChapterOptions<'_> {
    fn default() -> Self {
        ChapterOptions {
            heading_offset: 0,
            chapter_path: None,
            resolve_image: &|url| Some(url.to_string()),
        }
    }
}

/// Converts a markdown string to a LaTeX fragment.
pub fn markdown_to_tex(markdown: &str, opts: &ChapterOptions) -> String {
    let events: Vec<Event> = Parser::new_ext(markdown, parser_options()).collect();
    events_to_tex(events, opts)
}

/// Converts a stream of markdown events to a LaTeX fragment.
pub fn events_to_tex<'a>(
    events: impl IntoIterator<Item = Event<'a>>,
    opts: &ChapterOptions,
) -> String {
    // Footnote definitions can appear anywhere (usually at the end), but
    // LaTeX wants the text at the reference, so convert them up front.
    let mut body = Vec::new();
    let mut footnotes = HashMap::new();
    let mut iter = events.into_iter();
    while let Some(event) = iter.next() {
        if let Event::Start(Tag::FootnoteDefinition(label)) = event {
            let def: Vec<Event> = iter
                .by_ref()
                .take_while(|e| !matches!(e, Event::End(TagEnd::FootnoteDefinition)))
                .collect();
            let tex = Writer::new(opts, HashMap::new()).run(def);
            footnotes.insert(label.to_string(), tex.trim().to_string());
        } else {
            body.push(event);
        }
    }

    Writer::new(opts, footnotes).run(body)
}

/// Where we are in the document tree. Only the states that change how
/// nested content is written are tracked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ctx {
    Heading,
    Image,
    Link,
    Table,
    TableHead,
    CodeBlock,
    Other,
}

struct Table {
    cell: usize,
}

struct Writer<'o, 'a> {
    opts: &'o ChapterOptions<'a>,
    out: String,
    stack: Vec<Ctx>,
    /// Text events are buffered so that math delimiters split across
    /// several events (e.g. by backslash escapes) can still be found.
    text: String,
    /// Plain text of the heading being written, used to build its label.
    heading_text: String,
    heading_id: Option<String>,
    /// Heading ids already used in this chapter.
    used_ids: HashSet<String>,
    /// Alt text of the image being written.
    image_alt: String,
    image_path: Option<String>,
    code: String,
    code_lang: Option<String>,
    table: Option<Table>,
    /// Open lists; `true` for ordered ones.
    lists: Vec<bool>,
    footnotes: HashMap<String, String>,
}

impl<'o, 'a> Writer<'o, 'a> {
    fn new(opts: &'o ChapterOptions<'a>, footnotes: HashMap<String, String>) -> Self {
        Writer {
            opts,
            out: String::new(),
            stack: Vec::new(),
            text: String::new(),
            heading_text: String::new(),
            heading_id: None,
            used_ids: HashSet::new(),
            image_alt: String::new(),
            image_path: None,
            code: String::new(),
            code_lang: None,
            table: None,
            lists: Vec::new(),
            footnotes,
        }
    }

    fn run<'e>(mut self, events: impl IntoIterator<Item = Event<'e>>) -> String {
        for event in events {
            log::trace!("{:?}", event);
            self.event(event);
        }
        self.flush_text();
        self.out
    }

    fn inside(&self, ctx: Ctx) -> bool {
        self.stack.contains(&ctx)
    }

    /// Ensures the output ends with a blank line, i.e. a paragraph break.
    fn blank_line(&mut self) {
        if self.out.is_empty() {
            return;
        }
        while !self.out.ends_with("\n\n") {
            self.out.push('\n');
        }
    }

    fn event(&mut self, event: Event) {
        // Buffer text so math delimiters can span several text events.
        if let Event::Text(t) = &event {
            if self.inside(Ctx::CodeBlock) {
                self.code.push_str(t);
            } else if self.inside(Ctx::Image) {
                self.image_alt.push_str(t);
            } else {
                self.text.push_str(t);
            }
            return;
        }
        self.flush_text();

        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(_) => unreachable!(),
            Event::Code(code) => {
                if self.inside(Ctx::Image) {
                    self.image_alt.push_str(&code);
                    return;
                }
                if self.inside(Ctx::Heading) {
                    self.heading_text.push_str(&code);
                }
                self.out.push_str(r"\texttt{");
                self.out.push_str(&escape(&code));
                self.out.push('}');
            }
            Event::InlineMath(math) => {
                self.out.push_str(r"\(");
                self.out.push_str(&math);
                self.out.push_str(r"\)");
            }
            Event::DisplayMath(math) => {
                self.out.push_str(r"\[");
                self.out.push_str(&math);
                self.out.push_str(r"\]");
            }
            Event::Html(_) => {
                // Block HTML (including comments, issue #11) has no sensible
                // LaTeX equivalent, so it is dropped.
            }
            Event::InlineHtml(html) => {
                let tag = html.trim().to_ascii_lowercase();
                if tag.starts_with("<br") && !self.inside(Ctx::Heading) && !self.inside(Ctx::Table)
                {
                    self.out.push_str("\\newline\n");
                }
                // Other tags are dropped; the text between them is kept.
            }
            Event::FootnoteReference(label) => match self.footnotes.get(label.as_ref()) {
                Some(tex) => {
                    self.out.push_str(r"\footnote{");
                    self.out.push_str(tex);
                    self.out.push('}');
                }
                None => log::warn!("footnote `{}` is referenced but never defined", label),
            },
            Event::SoftBreak => {
                if self.inside(Ctx::Image) {
                    self.image_alt.push(' ');
                } else if self.inside(Ctx::Heading) || self.inside(Ctx::Table) {
                    self.out.push(' ');
                } else {
                    self.out.push('\n');
                }
            }
            Event::HardBreak => {
                if self.inside(Ctx::Heading) || self.inside(Ctx::Table) {
                    self.out.push(' ');
                } else {
                    self.out.push_str("\\newline\n");
                }
            }
            Event::Rule => {
                self.blank_line();
                self.out
                    .push_str("\\noindent\\rule{\\linewidth}{0.4pt}\n\n");
            }
            Event::TaskListMarker(checked) => {
                self.out.push_str(if checked {
                    r"\texttt{[x]}~"
                } else {
                    r"\texttt{[~]}~"
                });
            }
        }
    }

    fn start(&mut self, tag: Tag) {
        let ctx = match tag {
            Tag::Paragraph => {
                self.blank_line();
                Ctx::Other
            }
            Tag::Heading { level, id, .. } => {
                let depth = heading_depth(level) + self.opts.heading_offset;
                let cmd = SECTIONS[depth.min(SECTIONS.len() - 1)];
                self.blank_line();
                self.out.push('\\');
                self.out.push_str(cmd);
                self.out.push('{');
                self.heading_text.clear();
                self.heading_id = id.map(|id| id.to_string());
                Ctx::Heading
            }
            Tag::BlockQuote(_) => {
                self.blank_line();
                self.out.push_str("\\begin{quote}\n");
                Ctx::Other
            }
            Tag::CodeBlock(kind) => {
                self.blank_line();
                self.code.clear();
                self.code_lang = match kind {
                    CodeBlockKind::Fenced(info) => listings_language(&info).map(str::to_string),
                    CodeBlockKind::Indented => None,
                };
                Ctx::CodeBlock
            }
            Tag::List(start) => {
                if !self.out.ends_with('\n') {
                    self.out.push('\n');
                }
                match start {
                    None => self.out.push_str("\\begin{itemize}\n"),
                    Some(n) => {
                        self.out.push_str("\\begin{enumerate}\n");
                        if n != 1 {
                            let depth = self.enumerate_depth();
                            let counter = ["enumi", "enumii", "enumiii", "enumiv"][depth.min(3)];
                            self.out.push_str(&format!(
                                "\\setcounter{{{}}}{{{}}}\n",
                                counter,
                                n.saturating_sub(1)
                            ));
                        }
                    }
                }
                self.lists.push(start.is_some());
                Ctx::Other
            }
            Tag::Item => {
                // `{}` stops a leading `[` from being read as \item's
                // optional argument.
                self.out.push_str("\\item{} ");
                Ctx::Other
            }
            Tag::Table(alignments) => {
                self.blank_line();
                self.start_table(&alignments);
                self.table = Some(Table { cell: 0 });
                Ctx::Table
            }
            Tag::TableHead => {
                if let Some(t) = &mut self.table {
                    t.cell = 0;
                }
                Ctx::TableHead
            }
            Tag::TableRow => {
                if let Some(t) = &mut self.table {
                    t.cell = 0;
                }
                Ctx::Other
            }
            Tag::TableCell => {
                let head = self.inside(Ctx::TableHead);
                if let Some(t) = &mut self.table {
                    if t.cell > 0 {
                        self.out.push_str(" & ");
                    }
                    t.cell += 1;
                }
                if head {
                    self.out.push_str(r"\textbf{");
                }
                Ctx::Other
            }
            Tag::Emphasis => {
                self.out.push_str(r"\emph{");
                Ctx::Other
            }
            Tag::Strong => {
                self.out.push_str(r"\textbf{");
                Ctx::Other
            }
            Tag::Strikethrough => {
                self.out.push_str(r"\sout{");
                Ctx::Other
            }
            Tag::Superscript => {
                self.out.push_str(r"\textsuperscript{");
                Ctx::Other
            }
            Tag::Subscript => {
                self.out.push_str(r"\textsubscript{");
                Ctx::Other
            }
            Tag::Link {
                link_type,
                dest_url,
                ..
            } => {
                self.start_link(link_type, &dest_url);
                Ctx::Link
            }
            Tag::Image { dest_url, .. } => {
                self.image_alt.clear();
                self.image_path = (self.opts.resolve_image)(&dest_url);
                Ctx::Image
            }
            Tag::FootnoteDefinition(_)
            | Tag::HtmlBlock
            | Tag::MetadataBlock(_)
            | Tag::DefinitionList
            | Tag::DefinitionListTitle
            | Tag::DefinitionListDefinition => Ctx::Other,
        };
        self.stack.push(ctx);
    }

    fn end(&mut self, tag: TagEnd) {
        self.stack.pop();
        match tag {
            TagEnd::Paragraph => self.out.push_str("\n\n"),
            TagEnd::Heading(_) => {
                let id = self
                    .heading_id
                    .take()
                    .unwrap_or_else(|| normalize_id(&self.heading_text));
                self.out.push_str("}\n");
                if !id.is_empty() {
                    let id = unique_id(&id, &mut self.used_ids);
                    let label = heading_label(self.opts.chapter_path, &id);
                    self.out.push_str(&format!("\\label{{{}}}\n", label));
                }
                self.out.push('\n');
            }
            TagEnd::BlockQuote(_) => {
                self.blank_line();
                self.out.push_str("\\end{quote}\n\n");
            }
            TagEnd::CodeBlock => self.end_code_block(),
            TagEnd::List(_) => {
                let ordered = self.lists.pop().unwrap_or(false);
                if !self.out.ends_with('\n') {
                    self.out.push('\n');
                }
                self.out.push_str(if ordered {
                    "\\end{enumerate}\n"
                } else {
                    "\\end{itemize}\n"
                });
                if self.lists.is_empty() {
                    self.out.push('\n');
                }
            }
            TagEnd::Item => {
                if !self.out.ends_with('\n') {
                    self.out.push('\n');
                }
            }
            TagEnd::Table => {
                self.table = None;
                self.out.push_str("\\end{longtable}\n\n");
            }
            TagEnd::TableHead => {
                self.out.push_str(" \\\\\n\\hline\n\\endhead\n");
            }
            TagEnd::TableRow => self.out.push_str(" \\\\\n\\hline\n"),
            TagEnd::TableCell => {
                if self.inside(Ctx::TableHead) {
                    self.out.push('}');
                }
            }
            TagEnd::Emphasis
            | TagEnd::Strong
            | TagEnd::Strikethrough
            | TagEnd::Superscript
            | TagEnd::Subscript
            | TagEnd::Link => self.out.push('}'),
            TagEnd::Image => self.end_image(),
            TagEnd::FootnoteDefinition
            | TagEnd::HtmlBlock
            | TagEnd::MetadataBlock(_)
            | TagEnd::DefinitionList
            | TagEnd::DefinitionListTitle
            | TagEnd::DefinitionListDefinition => {}
        }
    }

    fn enumerate_depth(&self) -> usize {
        self.lists.iter().filter(|ordered| **ordered).count()
    }

    fn start_table(&mut self, alignments: &[Alignment]) {
        let n = alignments.len().max(1);
        // Share the line width evenly between the columns.
        let width = format!(r"\dimexpr(\linewidth-\tabcolsep*{})/{}\relax", 2 * n, n);
        let spec: String = alignments
            .iter()
            .map(|a| {
                let align = match a {
                    Alignment::Center => r"\centering",
                    Alignment::Right => r"\raggedleft",
                    Alignment::Left | Alignment::None => r"\raggedright",
                };
                format!(r">{{{}\arraybackslash}}p{{{}}}", align, width)
            })
            .collect();
        self.out
            .push_str(&format!("\\begin{{longtable}}{{{}}}\n\\hline\n", spec));
    }

    fn start_link(&mut self, link_type: LinkType, url: &str) {
        let url = url.trim();
        if link_type == LinkType::Email {
            self.out
                .push_str(&format!("\\href{{mailto:{}}}{{", escape_url(url)));
        } else if is_external(url) {
            self.out
                .push_str(&format!("\\href{{{}}}{{", escape_url(url)));
        } else if let Some(target) = self.internal_target(url) {
            self.out.push_str(&format!("\\hyperref[{}]{{", target));
        } else {
            // A link to a file we can't point at; keep the text only.
            self.out.push('{');
        }
    }

    /// Finds the `\label` a book-internal link should point at.
    fn internal_target(&self, url: &str) -> Option<String> {
        let (path, anchor) = match url.split_once('#') {
            Some((path, anchor)) => (path, Some(anchor)),
            None => (url, None),
        };
        let anchor = anchor.filter(|a| !a.is_empty()).map(normalize_id);
        let path = path.split('?').next().unwrap_or(path);

        // The chapter the link points into: this one for a bare `#anchor`.
        let target = if path.is_empty() {
            self.opts.chapter_path.map(Path::to_path_buf)
        } else {
            let target = match self.opts.chapter_path.and_then(Path::parent) {
                Some(dir) => dir.join(path),
                None => PathBuf::from(path),
            };
            let target = normalize_path(&target);
            match target.extension().and_then(|e| e.to_str()) {
                Some("md") => Some(target),
                Some("html") => Some(target.with_extension("md")),
                _ => return None,
            }
        };

        match (target, anchor) {
            (target, Some(anchor)) => Some(heading_label(target.as_deref(), &anchor)),
            (Some(target), None) => Some(chapter_label(&target)),
            (None, None) => None,
        }
    }

    fn end_image(&mut self) {
        let alt = escape(self.image_alt.trim());
        let Some(path) = self.image_path.take() else {
            if !alt.is_empty() {
                self.out.push_str(&format!(r"\emph{{[{}]}}", alt));
            }
            return;
        };

        if self.inside(Ctx::Heading) || self.inside(Ctx::Link) {
            // Most likely a badge: keep it inline and text-sized.
            self.out.push_str(&format!(
                r"\includegraphics[height=1em,keepaspectratio]{{{}}}",
                path
            ));
        } else if self.inside(Ctx::Table) {
            self.out.push_str(&format!(
                r"\includegraphics[width=\linewidth,keepaspectratio]{{{}}}",
                path
            ));
        } else {
            self.out.push_str(&format!(
                "\n\\begin{{center}}\n\\includegraphics[width=\\linewidth,height=0.8\\textheight,keepaspectratio]{{{}}}",
                path
            ));
            if !alt.is_empty() {
                self.out
                    .push_str(&format!("\\\\[0.5em]\n{{\\small\\emph{{{}}}}}", alt));
            }
            self.out.push_str("\n\\end{center}\n");
        }
    }

    fn end_code_block(&mut self) {
        let mut code = std::mem::take(&mut self.code);
        let lang = self.code_lang.take();

        // mdbook hides lines starting with `# ` in Rust examples.
        if matches!(lang.as_deref(), Some("rust")) {
            code = code
                .lines()
                .filter(|line| {
                    let l = line.trim_start();
                    !(l == "#" || l.starts_with("# "))
                })
                .map(|line| format!("{}\n", line))
                .collect();
        }
        if !code.ends_with('\n') {
            code.push('\n');
        }

        match lang {
            Some(lang) => self
                .out
                .push_str(&format!("\\begin{{lstlisting}}[language={}]\n", lang)),
            None => self.out.push_str("\\begin{lstlisting}\n"),
        }
        self.out.push_str(&code);
        self.out.push_str("\\end{lstlisting}\n\n");
    }

    /// Writes buffered text, passing math through untouched.
    fn flush_text(&mut self) {
        if self.text.is_empty() {
            return;
        }
        let text = std::mem::take(&mut self.text);
        if self.inside(Ctx::Heading) {
            self.heading_text.push_str(&text);
        }

        let mut rest = text.as_str();
        while !rest.is_empty() {
            match find_math(rest) {
                Some((start, end, open, close)) => {
                    self.out.push_str(&escape(&rest[..start]));
                    let inner = &rest[start + open.len()..end - close.len()];
                    let (o, c) = if open == "$$" {
                        (r"\[", r"\]")
                    } else {
                        (open, close)
                    };
                    self.out.push_str(o);
                    self.out.push_str(inner);
                    self.out.push_str(c);
                    rest = &rest[end..];
                }
                None => {
                    self.out.push_str(&escape(rest));
                    break;
                }
            }
        }
    }
}

/// Finds the first complete math span (MathJax-style delimiters, as used by
/// mdbook) in `text`. Returns its byte range and delimiters.
fn find_math(text: &str) -> Option<(usize, usize, &'static str, &'static str)> {
    const DELIMS: [(&str, &str); 3] = [(r"\(", r"\)"), (r"\[", r"\]"), ("$$", "$$")];
    DELIMS
        .iter()
        .filter_map(|(open, close)| {
            let start = text.find(open)?;
            let after = start + open.len();
            let len = text[after..].find(close)?;
            Some((start, after + len + close.len(), *open, *close))
        })
        .min_by_key(|(start, ..)| *start)
}

fn heading_depth(level: HeadingLevel) -> usize {
    level as usize - 1
}

/// Escapes text for use in a LaTeX document body.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str(r"\textbackslash{}"),
            '{' | '}' | '$' | '&' | '#' | '%' | '_' => {
                out.push('\\');
                out.push(c);
            }
            '~' => out.push_str(r"\textasciitilde{}"),
            '^' => out.push_str(r"\textasciicircum{}"),
            '\u{a0}' => out.push('~'),
            _ => out.push(c),
        }
    }
    out
}

/// Escapes a URL for use in `\href`.
fn escape_url(url: &str) -> String {
    let mut out = String::with_capacity(url.len());
    for c in url.chars() {
        match c {
            '#' | '%' | '{' | '}' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}

fn is_external(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    ["http://", "https://", "mailto:", "ftp://"]
        .iter()
        .any(|scheme| lower.starts_with(scheme))
}

/// Builds a heading id the same way mdbook does, so that `page.md#some-id`
/// links resolve to the matching `\label`.
pub fn normalize_id(content: &str) -> String {
    content
        .trim()
        .to_lowercase()
        .chars()
        .filter_map(|ch| {
            if ch.is_alphanumeric() || ch == '_' || ch == '-' {
                Some(ch)
            } else if ch.is_whitespace() {
                Some('-')
            } else {
                None
            }
        })
        .collect()
}

/// Makes `id` unique within a chapter the same way mdbook does, by adding a
/// numeric suffix to repeats.
fn unique_id(id: &str, used: &mut HashSet<String>) -> String {
    if used.insert(id.to_string()) {
        return id.to_string();
    }
    (1..)
        .map(|n| format!("{id}-{n}"))
        .find(|candidate| used.insert(candidate.clone()))
        .expect("ran out of heading ids")
}

/// The `\label` of a heading. Headings are scoped to their chapter, since
/// the same heading (e.g. "Options") often appears in several chapters.
pub fn heading_label(chapter: Option<&Path>, id: &str) -> String {
    match chapter {
        Some(path) => format!("{}:{}", chapter_label(path), id),
        None => id.to_string(),
    }
}

/// The `\label` placed at the start of each chapter, so that links to the
/// chapter's file resolve.
pub fn chapter_label(path: &Path) -> String {
    let path: String = path
        .components()
        .filter_map(|c| match c {
            Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/");
    let safe: String = path
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || "/._-".contains(c) {
                c
            } else {
                '-'
            }
        })
        .collect();
    format!("chapter:{}", safe)
}

/// Lexically resolves `.` and `..` components.
pub fn normalize_path(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// Maps a code block's info string to a language known to `listings` or
/// defined by the default template. Unknown languages get no highlighting,
/// since an unknown `language=` is a hard LaTeX error.
fn listings_language(info: &str) -> Option<&'static str> {
    let lang = info
        .split(|c: char| c == ',' || c.is_whitespace())
        .next()
        .unwrap_or("")
        .trim_start_matches('{')
        .trim_start_matches('.')
        .to_ascii_lowercase();
    let mapped = match lang.as_str() {
        "rust" | "rs" => "rust",
        "console" => "console",
        "sh" | "bash" | "zsh" | "shell" => "bash",
        "toml" => "toml",
        "json" => "json",
        "yaml" | "yml" => "yaml",
        "diff" | "patch" => "diff",
        "js" | "javascript" => "JavaScript",
        "hbs" | "handlebars" => "handlebars",
        "make" | "makefile" => "make",
        "c" => "C",
        "c++" | "cpp" | "cxx" => "C++",
        "go" => "Go",
        "haskell" | "hs" => "Haskell",
        "html" => "HTML",
        "xml" => "XML",
        "java" => "Java",
        "lua" => "Lua",
        "python" | "py" => "Python",
        "ruby" | "rb" => "Ruby",
        "sql" => "SQL",
        "tex" | "latex" => "TeX",
        "perl" => "Perl",
        "php" => "PHP",
        "r" => "R",
        "scala" => "Scala",
        "swift" => "Swift",
        _ => return None,
    };
    Some(mapped)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tex(md: &str) -> String {
        markdown_to_tex(md, &ChapterOptions::default())
    }

    #[test]
    fn paragraph() {
        assert_eq!(tex("Hello World"), "Hello World\n\n");
    }

    #[test]
    fn escapes_special_characters() {
        assert_eq!(
            tex(r"50% of $5 & #1 a_b {x} ~ ^ \\"),
            "50\\% of \\$5 \\& \\#1 a\\_b \\{x\\} \\textasciitilde{} \\textasciicircum{} \\textbackslash{}\n\n"
        );
    }

    #[test]
    fn headings_and_labels() {
        let out = tex("# Hello *big* `World`\n\n## Sub");
        assert!(
            out.contains("\\section{Hello \\emph{big} \\texttt{World}}\n\\label{hello-big-world}"),
            "{out}"
        );
        assert!(out.contains("\\subsection{Sub}\n\\label{sub}"), "{out}");
    }

    #[test]
    fn heading_offset_for_nested_chapters() {
        let opts = ChapterOptions {
            heading_offset: 1,
            ..Default::default()
        };
        let out = markdown_to_tex("# A\n\n###### deep", &opts);
        assert!(out.contains("\\subsection{A}"), "{out}");
        assert!(out.contains("\\subparagraph{deep}"), "{out}");
    }

    #[test]
    fn heading_with_hash_in_text_is_escaped() {
        // Issue #4: a `#` in a heading must not reach \label unescaped.
        let out = tex("## C# in practice");
        assert!(
            out.contains("\\subsection{C\\# in practice}\n\\label{c-in-practice}"),
            "{out}"
        );
    }

    #[test]
    fn duplicate_headings_get_unique_scoped_labels() {
        let opts = ChapterOptions {
            chapter_path: Some(Path::new("cli/build.md")),
            ..Default::default()
        };
        let out = markdown_to_tex("## Options\n\n## Options\n\n## Custom {#my-id}", &opts);
        assert!(
            out.contains("\\label{chapter:cli/build.md:options}\n"),
            "{out}"
        );
        assert!(
            out.contains("\\label{chapter:cli/build.md:options-1}\n"),
            "{out}"
        );
        assert!(
            out.contains("\\label{chapter:cli/build.md:my-id}\n"),
            "{out}"
        );
    }

    #[test]
    fn html_comments_are_dropped() {
        // Issue #11.
        let out = tex("<!-- hidden -->\n\nshown <!-- inline --> text");
        assert!(!out.contains("hidden") && !out.contains("inline"), "{out}");
        assert!(out.contains("shown  text"), "{out}");
    }

    #[test]
    fn lists() {
        let out = tex("- a\n- [x] b\n\n3. three\n4. four");
        assert!(
            out.contains("\\begin{itemize}\n\\item{} a\n\\item{} \\texttt{[x]}~b\n\\end{itemize}"),
            "{out}"
        );
        assert!(
            out.contains("\\begin{enumerate}\n\\setcounter{enumi}{2}\n\\item{} three"),
            "{out}"
        );
    }

    #[test]
    fn code_blocks() {
        let out = tex("```rust,ignore\n# use std::fmt;\nfn main() {}\n```\n\n```unknownlang\n100% raw_text\n```");
        assert!(
            out.contains("\\begin{lstlisting}[language=rust]\nfn main() {}\n\\end{lstlisting}"),
            "{out}"
        );
        assert!(
            out.contains("\\begin{lstlisting}\n100% raw_text\n\\end{lstlisting}"),
            "{out}"
        );
    }

    #[test]
    fn inline_code_is_escaped() {
        assert_eq!(tex("`a_b{}`"), "\\texttt{a\\_b\\{\\}}\n\n");
    }

    #[test]
    fn links() {
        let opts = ChapterOptions {
            chapter_path: Some(Path::new("guide/intro.md")),
            ..Default::default()
        };
        let out = markdown_to_tex(
            "[ext](https://a.b/c#d%20) [anchor](#Some-Thing) [page](../other.md) [sec](setup.md#install) [file](data.csv)",
            &opts,
        );
        assert!(out.contains("\\href{https://a.b/c\\#d\\%20}{ext}"), "{out}");
        assert!(
            out.contains("\\hyperref[chapter:guide/intro.md:some-thing]{anchor}"),
            "{out}"
        );
        assert!(out.contains("\\hyperref[chapter:other.md]{page}"), "{out}");
        assert!(
            out.contains("\\hyperref[chapter:guide/setup.md:install]{sec}"),
            "{out}"
        );
        assert!(out.contains("{file}"), "{out}");
    }

    #[test]
    fn tables() {
        let out = tex("| a | b |\n|---|--:|\n| 1 | 2 |");
        assert!(out.contains("\\begin{longtable}{"), "{out}");
        assert!(out.contains("\\textbf{a} & \\textbf{b} \\\\\n\\hline\n\\endhead\n1 & 2 \\\\\n\\hline\n\\end{longtable}"), "{out}");
    }

    #[test]
    fn footnotes() {
        let out = tex("Text[^1] more.\n\n[^1]: The *note*.");
        assert!(
            out.contains("Text\\footnote{The \\emph{note}.} more."),
            "{out}"
        );
        assert!(!out.contains("[^1]"), "{out}");
    }

    #[test]
    fn math_passes_through() {
        let out = tex(r"Inline \\(a_b^2\\) and \\[x_1\\] and $$y_2$$ but 5_000.");
        assert!(
            out.contains(r"Inline \(a_b^2\) and \[x_1\] and \[y_2\] but 5\_000."),
            "{out}"
        );
    }

    #[test]
    fn images() {
        let resolve = |url: &str| {
            if url == "ok.png" {
                Some("images/ok.png".to_string())
            } else {
                None
            }
        };
        let opts = ChapterOptions {
            resolve_image: &resolve,
            ..Default::default()
        };
        let out = markdown_to_tex("![An *ok* image](ok.png)\n\n![missing_one](no.svg)", &opts);
        assert!(out.contains("{images/ok.png}"), "{out}");
        assert!(out.contains("\\emph{An ok image}"), "{out}");
        assert!(out.contains("\\emph{[missing\\_one]}"), "{out}");
    }
}
