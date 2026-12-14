# Appendix 3. Working with a Maclisp System

The workflow is interactive: distinguish source being read, expressions being evaluated, and output being printed. An unexpected value may originate in reader syntax, a leftover binding from an earlier trial, or the function itself. Make a reproducible session by loading definitions into a clean environment before entering the test expressions.

If using a historical system, record host and interpreter versions, dependencies and the exact transcript. To port rather than emulate, keep tested behavior as the specification and implement the effectful boundary separately. The local study labs model selected algorithms in modern toolchains; running them does not verify the behavior of a historical Maclisp executable.
