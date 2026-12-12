# blog

A static blog whose generator is written in Spiral. The site is published at
<https://i574n.github.io/blog/>.

[![Open in GitHub Codespaces](https://github.com/codespaces/badge.svg)](https://github.com/codespaces/new?hide_repo_select=true&ref=main&repo=1422846800)

## Layout

| Path | What it holds |
| --- | --- |
| `engine/` | The site engine, one Spiral module per concern: `html` (escaping), `style` (the stylesheet), `post` (content blocks), `page` (entries: slug, title, date, kind `Article` or `Release`, authors, blurb, blocks), `index` (entry lists by year), `rss` (the feed), `site` (layout and the list of files to write), `build` (writes the files) |
| `posts/` | The entries themselves, as Spiral values; `posts/showcase.spi` holds the sample article and release, and `showcase::entries ()` lists them |
| `app/generate.spi` | The entry point: `showcase::entries () \|> site::files \|> build::write_files "dist"` |
| `app/generate.rs` | The Rust that Spiral generates from `app/generate.spi`, committed with its source |
| `generator/` | The Cargo package that builds `app/generate.rs` into the `blog-generate` binary |
| `dist/` | The generated site: `index.html`, `articles/` and `releases/` tabs, one `<slug>/index.html` per entry, `rss.xml`, `style.css` |
| `scripts/` | PowerShell 7 scripts, below |
| `spiral.toml` | The Spiral module list; packages come from `../spiral/lib`, so the spiral repository is cloned beside this one |

## Scripts

| Script | What it does |
| --- | --- |
| `init.ps1` | Clones the spiral repository beside this one if it is missing, then prepares its app build |
| `build.ps1` | Runs the Spiral tests of every engine and post module; prints `BLOG-OK blog/engine` |
| `generate.ps1` | Compiles `app/generate.spi` to Rust, builds `blog-generate` in release mode and runs it; prints how many site files `dist/` holds |
| `e2e.ps1` | Checks `dist/`: every entry has its page, every page is a whole document, the index lists every entry, articles and releases land on their own tab, and `rss.xml` has one item per entry |
| `publish.ps1` | Publishes the source tree view (`dist/tree.html`), regenerates the site, runs `e2e.ps1`, and copies built notebooks into `dist/notebooks/` |
| `workflow.ps1` | `init.ps1` then `build.ps1` |

## Adding an entry

Add a `page::entry` value to a module under `posts/`, return it from that module's `entries ()`, list a new module in `spiral.toml` and join its entries in `app/generate.spi`, then run `scripts/generate.ps1` and `scripts/e2e.ps1`.
