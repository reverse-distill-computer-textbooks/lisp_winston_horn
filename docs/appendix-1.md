# Appendix 1. Interlisp as a Distinct Dialect

The 1981 text introduces Maclisp and separately discusses Interlisp. Treat a port between the systems as a translation with tests, not as a spelling exercise. For example, two systems may print the same proper list but differ in handling a dotted pair, an unbound variable, or a call using a symbol as a function designator.

A sound migration starts with pure list transforms and records expected values and errors. Then isolate input/output, question-answering interfaces, editing and environmental tools. Test higher-order calls and free-variable behavior separately: those tests can reveal semantic differences when arithmetic examples still look identical. The historical appendix documents its own surface and era, not a promise of compatibility with contemporary Common Lisp.
