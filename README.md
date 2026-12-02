# mdbook-latex

![mdbook-latex logo][logo]

[logo]: https://github.com/user-attachments/assets/6f7aa30a-070d-4716-94f0-cb2480f487da

[![crates badge][crates-badge]][crates.io]
[![docs badge][docs-badge]][docs]
[![ci badge][ci-badge]][ci]
[![source badge][source-badge]][source]

[crates.io]: https://crates.io/crates/mdbook-latex
[crates-badge]: https://img.shields.io/badge/crates.io-v0.1.24-orange.svg?longCache=true

[docs]: https://docs.rs/crate/mdbook-latex
[docs-badge]: https://docs.rs/mdbook-latex/badge.svg

[ci]: https://travis-ci.org/lbeckman314/mdbook-latex
[ci-badge]: https://img.shields.io/travis/lbeckman314/mdbook-latex

[source]: https://github.com/lbeckman314/mdbook-latex
[source-badge]: https://img.shields.io/badge/source-github-blue

<!-- toc -->

- [Status of Rust Bookshelf](#status-of-rust-bookshelf)
- [Installation](#installation)
- [Uninstallation](#uninstallation)
- [Primary Dependencies](#primary-dependencies)
- [How's it Work?](#hows-it-work)
- [Contributing](#contributing)
  * [I found a problem. Should I create an issue with `mdbook-latex` or `md2tex`?](#i-found-a-problem-should-i-create-an-issue-with-mdbook-latex-or-md2tex)
- [Are We Stable Yet?](#are-we-stable-yet)
- [See Also](#see-also)
- [`mdbook-latex` failed to build my book! Now what? >:(](#mdbook-latex-failed-to-build-my-book-now-what-)
  * [Automatic Approach](#automatic-approach)
  * [Manual Approach](#manual-approach)
  * [Finally](#finally)
- [Status of Binary Releases](#status-of-binary-releases)

<!-- tocstop -->

An [mdbook](https://github.com/rust-lang-nursery/mdBook) backend for generating LaTeX and PDF documents. The markdown to LaTeX converter started life as [`md2tex`](https://github.com/lbeckman314/md2tex) and now lives in this crate (`src/convert.rs`), with the goal of eventually allowing alternative markdown to LaTeX converters. If you have developed your own markdown to LaTeX converter, I'd love to talk with you or share ideas! I'm at [liam@liambeckman.com](mailto:liam@liambeckman).

> **Warning**: Not yet stable — may eat, shred, and atomize your laundry! See the [**Are We Stable Yet?**](#are-we-stable-yet%3F) section for a roadmap to the production release.

> **Failure**: For what to do if and when `mdbook-latex` fails, see [**`mdbook-latex` failed to build my book! Now what? >:(**](#mdbook-latex-failed-to-build-my-book-now-what-). I'm also available via [e-mail](mailto:liam@liambeckman) if you have any questions or suggestions!

## Status of Rust Bookshelf

- ✅ compiles successfully
- 🍊 compiles but with warnings/errors
- ❌ compilation fails/not yet attempted

| Compiles? | Generated PDF                          | Generated LaTeX                 | Source                     | Online Version            |
| --------- | ---------------------------------      | -----------------------         | ----------------------     | ---------------------     |
| ❌        | [~~Cargo Book~~][cargo-pdf]            | [~~LaTeX~~][cargo-latex]        | [Source][cargo-src]        | [HTML][cargo-html]        |
| ❌        | [~~Edition Guide~~][edition-pdf]       | [~~LaTeX~~][edition-latex]      | [Source][edition-src]      | [HTML][edition-html]      |
| ❌        | [~~Embedded Rust Book~~][embedded-pdf] | [~~LaTeX~~][embedded-latex]     | [Source][embedded-src]     | [HTML][embedded-html]     |
| 🍊        | [Mdbook User Guide][mdbook-pdf]        | [LaTeX][mdbook-latex]           | [Source][mdbook-src]       | [HTML][mdbook-html]       |
| ❌        | [~~Rust Reference~~][reference-pdf]    | [~~LaTeX~~][reference-latex]    | [Source][reference-src]    | [HTML][reference-html]    |
| ❌        | [~~Rust By Example~~][example-pdf]     | [~~LaTeX~~][example-latex]      | [Source][example-src]      | [HTML][example-html]      |
| 🍊        | [Rust Programming Language][rust-pdf]  | [LaTeX][rust-latex]             | [Source][rust-src]         | [HTML][rust-html]         |
| ❌        | [~~Rustc Book~~][rustc-pdf]            | [~~LaTeX~~][rustc-latex]        | [Source][rustc-src]        | [HTML][rustc-html]        |
| ❌        | [~~Rustdoc Book~~][rustdoc-pdf]        | [~~LaTeX~~][rustdoc-latex]      | [Source][rustdoc-src]      | [HTML][rustdoc-html]      |
| ❌        | [~~Rustonomicon~~][rustonomicon-pdf]   | [~~LaTeX~~][rustonomicon-latex] | [Source][rustonomicon-src] | [HTML][rustonomicon-html] |
| ❌        | [~~Unstable Book~~][unstable-pdf]      | [~~LaTeX~~][unstable-latex]     | [Source][unstable-src]     | [HTML][unstable-html]     |

[rust-pdf]: https://github.com/lbeckman314/mdbook-latex/releases/download/v0.1.24/The.Rust.Programming.Language.pdf
[rust-latex]: https://github.com/lbeckman314/mdbook-latex/releases/download/v0.1.24/The.Rust.Programming.Language.tex
[rust-src]: https://github.com/rust-lang/book
[rust-html]: https://doc.rust-lang.org/book/

[mdbook-pdf]: https://github.com/lbeckman314/mdbook-latex/releases/download/v0.1.24/mdBook.Documentation.pdf
[mdbook-latex]: https://github.com/lbeckman314/mdbook-latex/releases/download/v0.1.24/mdBook.Documentation.tex
[mdbook-src]: https://github.com/rust-lang-nursery/mdBook/tree/master/book-example
[mdbook-html]: https://rust-lang-nursery.github.io/mdBook/

[example-pdf]: https://github.com/lbeckman314/mdbook-latex/releases
[example-latex]: https://github.com/lbeckman314/mdbook-latex/releases
[example-src]: https://github.com/rust-lang/rust-by-example
[example-html]: https://doc.rust-lang.org/stable/rust-by-example/

[edition-pdf]: https://github.com/lbeckman314/mdbook-latex/releases
[edition-latex]: https://github.com/lbeckman314/mdbook-latex/releases
[edition-src]: https://github.com/rust-lang-nursery/edition-guide
[edition-html]: https://doc.rust-lang.org/edition-guide/index.html

[rustc-pdf]: https://github.com/lbeckman314/mdbook-latex/releases
[rustc-latex]: https://github.com/lbeckman314/mdbook-latex/releases
[rustc-src]: https://github.com/rust-lang/rustc-guide
[rustc-html]: https://doc.rust-lang.org/rustc/index.html

[cargo-pdf]: https://github.com/lbeckman314/mdbook-latex/releases
[cargo-latex]: https://github.com/lbeckman314/mdbook-latex/releases
[cargo-src]: https://github.com/rust-lang/cargo/tree/master/src/doc
[cargo-html]: https://doc.rust-lang.org/cargo/index.html

[rustdoc-pdf]: https://github.com/lbeckman314/mdbook-latex/releases
[rustdoc-latex]: https://github.com/lbeckman314/mdbook-latex/releases
[rustdoc-src]: https://github.com/rust-lang/rust/tree/master/src/doc/rustdoc
[rustdoc-html]: https://doc.rust-lang.org/rustdoc/index.html

[reference-pdf]: https://github.com/lbeckman314/mdbook-latex/releases
[reference-latex]: https://github.com/lbeckman314/mdbook-latex/releases
[reference-src]: https://github.com/rust-lang-nursery/reference
[reference-html]: https://doc.rust-lang.org/reference/index.html

[rustonomicon-pdf]: https://github.com/lbeckman314/mdbook-latex/releases
[rustonomicon-latex]: https://github.com/lbeckman314/mdbook-latex/releases
[rustonomicon-src]: https://github.com/rust-lang-nursery/nomicon
[rustonomicon-html]: https://doc.rust-lang.org/nomicon/index.html

[unstable-pdf]: https://github.com/lbeckman314/mdbook-latex/releases
[unstable-latex]: https://github.com/lbeckman314/mdbook-latex/releases
[unstable-src]: https://github.com/rust-lang/rust/tree/master/src/doc/unstable-book
[unstable-html]: https://doc.rust-lang.org/unstable-book/index.html

[embedded-pdf]: https://github.com/lbeckman314/mdbook-latex/releases
[embedded-latex]: https://github.com/lbeckman314/mdbook-latex/releases
[embedded-src]: https://github.com/rust-embedded/book
[embedded-html]: https://rust-embedded.github.io/book/

## Installation

### Requirements

- [Rust](https://www.rust-lang.org/)
- [mdbook](https://github.com/rust-lang/mdBook) 0.5 or newer
- For PDF output: the [Tectonic support libraries](https://tectonic-typesetting.github.io/en-US/install.html#the-cargo-install-method) (harfbuzz, ICU, freetype, graphite2, fontconfig, libpng) and `pkg-config`, which the embedded Tectonic engine is linked against. On macOS: `brew install pkg-config harfbuzz icu4c freetype graphite2 fontconfig libpng`, then point pkg-config at Homebrew's ICU (which isn't linked by default) while installing: `PKG_CONFIG_PATH="$(brew --prefix icu4c)/lib/pkgconfig" cargo install mdbook-latex`.

If you only need the `.tex` file (or prefer to run `xelatex`/`tectonic` yourself), you can skip the support libraries with `cargo install mdbook-latex --no-default-features`.

### Cargo install + Configuration

```sh
cargo install mdbook-latex
```

Add the following `toml` configuration to `book.toml`.

```toml
[output.latex]
latex    = true  # default = true
pdf      = true  # default = false
markdown = true  # default = false
```

The next `mdbook build` command will produce LaTeX and PDF files (and the markdown file of your mdbook) in the `book/latex/` directory.

All options:

| Option            | Default    | Description |
| ----------------- | ---------- | ----------- |
| `latex`           | `true`     | Write `<title>.tex`. |
| `pdf`             | `false`    | Typeset `<title>.pdf` with the embedded Tectonic engine (the first run downloads TeX support files). |
| `markdown`        | `false`    | Write all chapters concatenated into `<title>.md`. |
| `ignores`         | `[]`       | Names of chapters to leave out, e.g. `["Contributors"]`. |
| `custom-template` | none       | Path (relative to `book.toml`) of a LaTeX template to use instead of the [built-in one](src/template.tex). The book is inserted after a `%% mdbook-latex begin` line, or before `\end{document}`. The generated LaTeX uses `hyperref`, `graphicx`, `listings`, `longtable`, `array` and `ulem`. |
| `date`            | `\today`   | Contents of the `\date{}` macro. |

Images must be PNG, JPEG or PDF; other formats (such as SVG) and remote images are skipped with a warning.

## Uninstallation

To uninstall `mdbook-latex`, enter the following in a shell:

```sh
cargo uninstall mdbook-latex
```

Then delete the `[output.latex]` configuration in `book.toml`:

```diff
- [output.latex]
- latex    = true
- pdf      = true
- markdown = true
```

## Primary Dependencies

`mdbook-latex` is built upon some really wonderful projects, including:

- [pulldown-cmark](https://github.com/raphlinus/pulldown-cmark): Parses the markdown source AST.
- [Tectonic](https://tectonic-typesetting.github.io/en-US/): Creates the final PDF file from the transformed LaTeX code.
- [md2tex](https://github.com/lbeckman314/md2tex): The original markdown to LaTeX converter, itself a fork of [md2pdf](https://gitea.tforgione.fr/tforgione/md2pdf/), a great utility for converting markdown code to LaTeX and PDF's. As of version 0.3 its converter is vendored into this crate (`src/convert.rs`) so the two can evolve together.

## How's it Work?

Broadly speaking, there are three steps, or "transformations", from `mdbook` source to PDF output:

1) **mdbook source to JSON-organized markdown** (`mdbook-latex`): retrieves the JSON formatted data from `mdbook`.
2) **markdown to LaTeX** (`src/convert.rs`): converts each chapter's markdown to LaTeX, nesting headings according to the chapter's depth in `SUMMARY.md`, and inserts the result into the template.
3) **LaTeX to PDF** (`tectonic`): creates PDF document from LaTeX input.

## Contributing

Pull requests, forks, and plain old copy-pasting are actively encouraged! Also, I am relatively new to Rust (and programming in general) so recommendations or advice in general is always appreciated.

### I found a problem. Should I create an issue with `mdbook-latex` or `md2tex`?

`mdbook-latex`. As of version 0.3 the markdown to LaTeX conversion happens in this crate, so LaTeX errors belong here too. But any issue is a good issue, so don't worry if it's in the "right" repository or not, I should be able to see it regardless!

## Are We Stable Yet?

Below is a list of features I am currently working on (loosely in a "top-down" direction).

- [x] Add support for equation delimiters "\( x^2 \)" "\[ x^2 \]".
- [ ] Allow SVG images (convert to PNG for LaTeX). *Supported by `md2tex` through resvg; not yet ported to the vendored converter in 0.3.*
- [x] Add CI/CD pipeline (GitHub Actions)
- [x] Move all LaTeX data to single template file (src/template.tex).
- [ ] Add support for raw HTML tables.
- [ ] Add syntax highlighting via [syntect](https://github.com/trishume/syntect) à la [lumpy-leandoc](https://github.com/ratmice/lumpy-leandoc).
- [ ] Add parallel transformations via [Rayon](https://github.com/rayon-rs/rayon) à la [lumpy-leandoc](https://github.com/ratmice/lumpy-leandoc).
- [ ] Use [lumpy-leandoc](https://github.com/ratmice/lumpy-leandoc)'s method for handling events (replace `current` event with `fold`).
- [ ] Compile *The Rust Book* and *mdbook* documentation without any errors or warnings (e.g. missing Unicode characters). See [Status of Rust Bookshelf](#status-of-rust-bookshelf) for up to date progress.
- [x] Put "tectonic" dependency in "pdf" feature configuration.
- [ ] Add "table of contents" mdbook toml option.
- [x] Add "markdown" mdbook toml option.
- [ ] Add "number of words" mdbook toml option.
- [ ] Add "examples" directory.
- [ ] Create documentation and move relevent docs to md2tex.
- [ ] Add option for custom LaTeX headers.
- [ ] Add option for alternative markdown-to-latex converter plugin.
- [x] Add test suites.
- [ ] Cross compile binaries ([trust](https://github.com/japaric/trust))
- [ ] Add option to generate PDF with [mdproof](https://github.com/Geemili/mdproof) to skip LaTeX dependencies.
- [ ] Complete acordance with the [CommonMark spec](https://spec.commonmark.org/).

## See Also

The following projects served as guidance for `mdbook-latex` (or are simply cool enough that they deserve to be shared!):

- [mdbook-epub](https://github.com/Michael-F-Bryan/mdbook-epub): A backend for mdbook that creates EPUB files.
- [mdbook-linkcheck](https://github.com/Michael-F-Bryan/mdbook-linkcheck): A backend for `mdbook` that will verify URL links.
- [LaTeX-rs](https://github.com/Michael-F-Bryan/latex-rs): A cool library for programmatic LaTeX generation that I hope to eventually incorporate.
- [crowbook](https://github.com/lise-henry/crowbook/): A rich program that can generate HTML, PDF, **and** EPUB files from markdown code. Has a neat [online demo page](http://vps.crowdagger.fr/crowbook/) to try it out interactively. Similar in some respects to `mdbook`, but with an added focus on "novels and fiction". Though general enough to handle a lot of different projects.
- [no starch press](https://nostarch.com/Rust2018): *The Rust Programming Language* made professionally by a proper publishing company. Guranteed to have fewer errors than `mdbook-latex`!
- [lumpy-leandoc](https://github.com/ratmice/lumpy-leandoc): A more elegant approach to markdown-LaTeX conversion via `pulldown_cmark` than that currently provided by `md2tex`. Also includes parallelism via [Rayon](https://github.com/rayon-rs/rayon) and syntax highlighting via [syntect](https://github.com/trishume/syntect)!

## `mdbook-latex` failed to build my book! Now what? >:(

### Automatic Approach

Oops! That means I still have more work to do. If you **absolutely need your PDF right now**, then the quicket option is to select the `print` icon in the upper right corner of the online page of your book.

Another method is to run the markdown file through an alternative markdown to LaTeX converter like [`pandoc`](https://pandoc.org/):

```sh
pandoc --from markdown --to latex book/latex/MY_BOOK.md -o book/latex/MY_BOOK.pdf
```

Or run it through a free (as in free parking) online solution:
- https://www.markdowntopdf.com/
- https://md2pdf.netlify.com/
- https://dillinger.io/

### Manual Approach

If, however, you don't mind getting your hands dirty with LaTeX, here is my process for when the build step fails:

1) Change the latex configuration in `book.toml` to only output LaTeX and markdown files:

```toml
[output.latex]
latex = true
pdf = false
markdown = true
```

2) First see where `tectonic` is running into errors by manually running it and looking for `! LaTeX Error`:

```sh
tectonic book/latex/MY_BOOK.tex

note: this is a BETA release; ask questions and report bugs at https://tectonic.newton.cx/
Running TeX ...
error: something bad happened inside TeX; its output follows:

===============================================================================
(MY_BOOK.tex
.
.
.
! LaTeX Error: Missing \begin{document}.

See the LaTeX manual or LaTeX Companion for explanation.
Type  H <return>  for immediate help.
 ...

l.260 \clearpage

No pages of output.
Transcript written on MY_BOOK.log.
===============================================================================

error: the TeX engine had an unrecoverable error
caused by: halted on potentially-recoverable error as specified
```

Aha! `! LaTeX Error: Missing \begin{document}.`

In this example, `mdbook-latex` failed to output the very important `\begin{document}` line.

3) Fix the grievous goof-up in your favorite editor and rerun `tectonic` (repeat this step until tectonic successfully compiles the PDF):

```sh
ed book/latex/MY_BOOK.tex

tectonic book/latex/MY_BOOK.tex
```

Is it an elegant approach? No. Does it work? Sometimes. Is it a pain? Always.

### Finally

If you're feeling especially adventurous, create an issue or get in touch with me ([liam@liambeckman.com](mailto:liam@liambeckman)) to help prevent the same errors in the future. I'm more than happy to work with you to get your document compiled!

: ^ )

## Status of Binary Releases

- ✅ binary available
- ❌ binary not available

| Binary?   | Target                                                             |
| --------- | ---------                                                          |
| ❌        | [~~armv7-unknown-linux-gnueabihf~~][armv7-unknown-linux-gnueabihf] |
| ❌        | [~~i686-pc-windows-gnu~~][i686-pc-windows-gnu]                     |
| ❌        | [~~i686-unknown-linux-gnu~~][i686-unknown-linux-gnu]               |
| ❌        | [~~x86_64-apple-darwin~~][x86_64-apple-darwin]                     |
| ❌        | [~~x86_64-pc-windows-gnu~~][x86_64-pc-windows-gnu]                 |
| ❌        | [~~x86_64-unknown-freebsd~~][x86_64-unknown-freebsd]               |
| ✅        | [x86_64-unknown-linux-gnu][x86_64-unknown-linux-gnu]               |
|           |                                                                    |

[armv7-unknown-linux-gnueabihf]: https://github.com/lbeckman314/mdbook-latex/releases/
[i686-pc-windows-gnu]: https://github.com/lbeckman314/mdbook-latex/releases/
[i686-unknown-linux-gnu]: https://github.com/lbeckman314/mdbook-latex/releases/
[x86_64-apple-darwin]: https://github.com/lbeckman314/mdbook-latex/releases/
[x86_64-unknown-freebsd]: https://github.com/lbeckman314/mdbook-latex/releases/
[x86_64-unknown-linux-gnu]: https://github.com/lbeckman314/mdbook-latex/releases/
[x86_64-pc-windows-gnu]: https://github.com/lbeckman314/mdbook-latex/releases/leatest/mdbook-latex-v0.1.24-x86_64-unknown-linux-gnu.tar.gz

