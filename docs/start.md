# Start here

Patrick Henry Winston and Berthold K. P. Horn's *LISP*, Addison-Wesley, 1981 (ISBN 0-201-08329-9), teaches symbolic programming through the historical MACLISP dialect. This original companion follows the [first edition's printed contents](https://www.atarimania.com/documents/LISP.pdf#page=8), with original worked examples. It is not a MACLISP manual, a transcription, or a guide to the later Common Lisp-based editions.

![One input expression can be read as data or interpreted with an environment](../images/evaluation.svg)

## Use the guide

Read Chapters 1–12 to build up from forms and bindings to representation and algorithms. Chapters 13–23 reuse those tools to model plans, inspect traces, match structures, interpret languages, and generate code. The side panel and [chapter index](../CHAPTERS.md) are generated from the same manifest. Use page headings for section navigation and search for terms in titles or body text. Source section descriptions are unnumbered; the companion preserves their order but uses its own wording.

## Connected components lab

Two raster passes label foreground regions with **four-neighbor connectivity**. During the first pass only the north and west cells have been visited, so new bridges record equivalences rather than rewriting previous labels. The second pass resolves and compacts the labels. Inspect diagonally touching pixels separately from an input where two provisional regions meet. Read [Chapter 10](10.md) for the distinction between object features and pixel-level connectivity.

- [Python source](../examples/python/components.py)
- [Rust source](../examples/rust/components.rs)

## Scoping lab

Trace the same function called under two environments. With lexical lookup the definition supplies the parent environment; with dynamic lookup the caller supplies it. Argument evaluation and function-body lookup are separate events. The lab is deliberately smaller than a historical Lisp interpreter and makes the **lexical versus dynamic** distinction observable without a host-language `eval`. See [Chapter 23](23.md).

- [Python source](../examples/python/scoping.py)
- [Rust source](../examples/rust/scoping.rs)

## A reading strategy

Trace one tiny example by hand first. Write down which expressions are data, where a variable lookup starts, and which object identities are shared. Then change exactly one input or design assumption and predict the new result. That same approach works for the interpreter, binary images, and the rule systems.
