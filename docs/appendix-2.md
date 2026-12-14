# Appendix 2. A Function Reference by Role

Read the historical reference as a map of operations, then check a primitive's specific argument contract before porting code. For a list of pairs, the distinctions are between selecting a field, building or sharing new structure, destructive replacement, and checking a structural or identity relation. An association lookup can return the whole association, not just the field a caller wanted.

Build a personal reference with four columns: operation, required input shape, returned value, and effects or shared storage. Include an empty-list test, a non-list or improper-list test if applicable, and a shared-tail case for any mutation. Modern documentation is helpful for the target implementation, but isn't evidence about the historic one.
