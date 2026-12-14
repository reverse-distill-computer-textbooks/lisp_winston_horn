# Appendix 4. Notes on Numeric and Binding Details

Read these notes alongside the earlier function-definition and evaluation chapters. Their terminology reflects historical Maclisp, so translate it to modern vocabulary only after tracing a program.

## Check the difference between integer and floating operations
A fixed-size integer has an exact range; an exact bignum extends that range with more storage. A floating representation trades exactness for range and can round numbers that have no finite binary expansion. When comparing dialects, document overflow behavior, division and coercion instead of assuming an integer-looking printed result is an integer.

## Separate rebinding a parameter from mutating a shared object
A parameter binding and its argument object are different things. In a modern value-passing description, a reference to a pair can be passed as a value. Rebinding the formal name need not change the caller's binding, yet destructive modification through the reference can change the pair visible to both. This explains why the historical terminology resists a naive choice between copying the full argument and passing the caller's variable location.

## Distinguish dynamic lookup from lexical capture
Given a free name in a helper, shadow it in a caller and compare the result with calling the helper from its definition context. Dynamic lookup follows active bindings; lexical lookup follows the definition structure. The difference is observable even when the formal argument list is identical.

## Treat LEXPR as a historical variable-arity mechanism
Variable arity allows one function to receive a run-time count of already-evaluated arguments instead of declaring a single fixed number. Do not confuse variable arity with a FEXPR's control over argument evaluation. A modern rest parameter can illustrate the broad idea but does not establish equivalent conventions for argument inspection or binding.
