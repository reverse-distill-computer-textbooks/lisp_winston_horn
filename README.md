# LISP (1981): study guide

An independent companion to Patrick Henry Winston and Berthold K. P. Horn, *LISP*, first edition, Addison-Wesley, 1981, ISBN 0-201-08329-9. The [first-edition facsimile](https://www.atarimania.com/documents/LISP.pdf#page=8) verifies 23 chapters across two parts and four appendices. In this edition MACLISP is the historical center of gravity. Later editions and modern ANSI Common Lisp are not interchangeable with it.

Start with the [chapter index](CHAPTERS.md) or run the searchable reader locally:

```sh
python3 -m http.server 8000
```

Open `http://localhost:8000/` from your browser. The reader loads Markdown rendering, sanitization and syntax highlighting libraries from CDNs. The chapter Markdown and lab code also work without the reader. This repository is private; there is no public Pages URL.

## Run the labs

The standalone labs use only standard-library code. Use Python 3.10+ and a current stable Rust compiler.

```sh
python3 examples/python/components.py
python3 examples/python/components.py --test
python3 examples/python/scoping.py
python3 examples/python/scoping.py --test

rustc --edition 2021 examples/rust/components.rs -o /tmp/lisp-components
/tmp/lisp-components
rustc --edition 2021 --test examples/rust/components.rs -o /tmp/lisp-components-tests
/tmp/lisp-components-tests
rustc --edition 2021 examples/rust/scoping.rs -o /tmp/lisp-scoping
/tmp/lisp-scoping
rustc --edition 2021 --test examples/rust/scoping.rs -o /tmp/lisp-scoping-tests
/tmp/lisp-scoping-tests
```

The notes, lab implementations, and diagram are original. Study questions are not copied from the book. The [license](LICENSE) applies to this companion only.
