# Embedding

An application can show Markdown the way Arto does in a window of its own:
`arto-markdown` renders the HTML, and Arto's frontend, which the same crate
carries, draws what the HTML leaves to script — Mermaid diagrams, math and
the colours of code. The host keeps its window: its keys, its scrolling, its
links and its theme stay its own.

## What a host is given

Every render returns, with the HTML, the libraries that HTML needs
(`RenderResult::libraries`): Pele, which draws Mermaid diagrams, KaTeX, and
highlight.js in a common or a complete build. A document that draws no
diagram needs no Pele, one that sets no formula needs no KaTeX, and the
complete highlight.js is needed only for a language outside the common build.
`Libraries::iter` yields them in the order to load them, each with the name
the manifest below lists it under.

The bundles themselves come in two forms, built from the same version as the
renderer:

- `arto_markdown::frontend`, there when the crate's `frontend` feature is on,
  carries them as Rust strings: `STYLESHEET`, the styles of a rendered
  document; `RUNTIME`, the script that draws it, published as
  `window.ArtoRenderer`; the library bundles, which `Libraries::scripts`
  yields in the order to load them; and `HTML_EMBED_FRAME`, the script the
  runtime runs inside an HTML embed's frame, with `draws_html_embed`, which
  says whether a fragment has one.
- As files, for a host that loads them from its own package rather than
  compiling them in, described by the manifest below. The crate's package
  carries them, and so does the npm package `@arto-app/markdown`, under
  `@arto-app/markdown/bundles/`.

## In a browser

`@arto-app/markdown/wasm` is the renderer built for the browser. Once its
default export has loaded the WebAssembly, `render`, `renderWithToc`,
`renderDetached` and `renderPreview` render as the crate's functions of the
same names do, to the same HTML. Each takes the Markdown, the path the
document is rendered at, the options as `config.json` names them, and the
files the document names. It returns the HTML with the headings, the images
left to the host, the reading profile and the libraries the HTML needs, by
their manifest names. A document the parser gives up on throws.

The files are an object with `stat` and `read`, answering for the paths the
host renders documents at as `Files` does. Without one, no file a document
names exists: a link to another document is marked missing and a local image
is not drawn. Images are inlined unless the options name the URL the host
serves them under.

## Through UniFFI

`arto-markdown-uniffi` offers the same render functions to the languages
UniFFI generates bindings for, Swift and Kotlin among them, with the same
arguments and the same result. An option left out keeps the renderer's
default. The files are the host's implementation of the `Files` interface;
without one, no file a document names exists. A document the parser gives up
on is a `RenderError`.

The library bundles are the ones `arto page` and Quick Look embed.
`arto-frontend`, the crate they were published in before, hands a host the
same module under its old name.

## The manifest

`manifest.json`, written by the build beside the bundles and shipped in the
crate's package with them, names each file. It is a JSON object:

```json
{
  "version": 1,
  "stylesheet": { "file": "embed.css", "integrity": "sha256-…" },
  "runtime": { "file": "embed.iife.js", "integrity": "sha256-…" },
  "htmlEmbedFrame": { "file": "html-embed-frame.js", "integrity": "sha256-…" },
  "libraries": {
    "mermaid": { "file": "page-mermaid.iife.js", "integrity": "sha256-…" },
    "math": { "file": "page-math.iife.js", "integrity": "sha256-…" },
    "hljs-common": { "file": "page-hljs-common.iife.js", "integrity": "sha256-…" },
    "hljs-all": { "file": "page-hljs-all.iife.js", "integrity": "sha256-…" }
  }
}
```

- `version` is the manifest's form, `1`. A form a host does not know is
  one it cannot read.
- `stylesheet`, `runtime` and `htmlEmbedFrame` are the files `STYLESHEET`,
  `RUNTIME` and `HTML_EMBED_FRAME` hold.
- `libraries` has one entry per library, under the name `Library::name` gives
  it, so a render's libraries name their files.
- `file` is the file's name, relative to the manifest.
- `integrity` is `sha256-` and the base64 of the file's SHA-256: what a
  `<script integrity>` and a `Content-Security-Policy` hash source take, and
  what changes whenever the file does.

## Placing a document

The fragment `arto-markdown` renders goes inside a viewer element:

```html
<div class="markdown-viewer">
  <article class="markdown-body"><!-- the rendered fragment --></article>
</div>
```

The stylesheet is loaded, then the runtime, then the library bundles the
render named.

```mermaid
sequenceDiagram
    participant H as Host
    participant M as arto-markdown
    H->>M: render the Markdown
    M-->>H: the HTML fragment and the libraries it needs
    Note over H: load the stylesheet, the runtime,<br/>then those libraries' bundles
    H->>H: ArtoRenderer.render(viewer)
```

## The stylesheet stays in the viewer

Every rule of `STYLESHEET` applies inside an element of class
`markdown-viewer` and nowhere else. The design tokens are declared on that
element and the theme is named on it, so a `data-theme` or a custom property
the host declares on its own root is left alone, and nothing outside the
viewer is restyled. The host's own rules still reach into the viewer, as they
reach any element of its page.

The viewer is painted as Arto paints the page around a document: its padding,
its background and the reading measure. A host overrides those on the viewer
like any other style.

## The script API

`window.ArtoRenderer.render(viewer)` draws what the fragment inside `viewer`
leaves to script, and gives each code block a button that copies it through
the browser's clipboard. It names the current theme on `viewer` and gives it the
class `markdown-viewer` if it does not have it. Each diagram, formula and code
block is drawn as it comes near the visible part of the page, so a long
document costs what is on screen.

Calling `render` again on the same viewer after the host replaced its content
— a file changed on disk — draws the new content; what was drawn already is
left as it is. A viewer taken out of the page, and a block taken out before
it was drawn, are forgotten without the host saying so. The bundles the
new content needs are the host's to load first: the render of a document that
gained its first diagram or formula names the library it now needs, and what
a missing bundle would draw is left undrawn.

`window.ArtoRenderer.setTheme(theme)` repaints every viewer rendered so far,
and every one rendered after, in one of GitHub's themes, named as
`config.json` names them (`light`, `dark_dimmed`, …). Diagrams take the new
colours from the stylesheet like the rest of the document, so nothing is drawn
again and the promise it returns settles at once. Until it is called, a viewer
is painted `light`. An image written as a `<picture>` with
`prefers-color-scheme` sources follows this theme rather than the system's,
in `render` and in `setTheme` alike.

An HTML embed is drawn in a sandboxed `<iframe srcdoc>`, which runs no script
of the document's and cannot reach the host's page; `setTheme` reaches it by
message. Such a frame is held to the host page's `Content-Security-Policy` as
well as its own, so a host that allowlists scripts by hash adds the hash of
`HTML_EMBED_FRAME` for a fragment that `draws_html_embed`, or the frame keeps
its first height and theme.

The runtime does nothing until `render` is called and touches nothing outside
the viewers it was handed: no keyboard handler, no scrolling, no observer of
the host's document. Its one listener on the host's window takes the height
an HTML embed's frame reports, and only from a frame it drew.

## Where the files come from

Rendering a document asks about the files it names: whether a linked document
exists, and what an image holds. The render functions ask this machine's
disk. A host that keeps its documents elsewhere — a browser, a phone, a
database — renders through `Renderer` with an implementation of `Files` of
its own, and the document comes out as it would from the disk holding the
same files: a link to a file the host does not have is marked missing, and an
image the host holds is drawn.

The host names files by the paths it renders documents at. It answers two
paths that name one file with one spelling, which is the path a deferred
image reports and what its URL is made from.

## What the host keeps

Links, images and source positions stay as `arto-markdown` writes them: a
document link is a `span.md-link` with its `data-md-link`, a block carries its
`data-source-range`, and images resolved with `ImageResolution::Deferred` are
for the host to serve. Such an image's URL is the base URL the host gave, `/`
and the id the render reported for it, followed by `.` and the file's
extension when it has one; the host looks the id up without the extension.
A document link pressed with the left or middle button
calls `window.handleMarkdownLinkClick(path, button)` once, which the host
defines; the runtime does not. It does so in a rendered viewer whether or not
the page's `Content-Security-Policy` allows inline event handlers, so a host
needs no `'unsafe-inline'` or `'unsafe-hashes'` for its links. `path` is the
link's target as the document wrote it —
relative to the document's own folder, fragment included — and resolving it
is the host's. The runtime opens no viewer of its own for a diagram, a
formula or an image; a link around one still behaves as a link.

## Compatibility

The markup above, the stylesheet's confinement and the script API are one
interface with the HTML `arto-markdown` writes. A change to any of them is a
breaking change.
