"""A constructed-AST evaluator for comparing lexical and dynamic scope.

Forms: int, variable name, ('let', name, initializer, body),
('fn', parameter, body), ('call', function, argument). This is not MACLISP.
"""
import sys
from dataclasses import dataclass


@dataclass(frozen=True)
class Closure:
    parameter: str
    body: object
    saved_env: tuple


def evaluate(expr, lexical=True, env=()):
    """Evaluate in a persistent nearest-binding-first environment."""
    if isinstance(expr, int):
        return expr
    if isinstance(expr, str):
        for name, value in env:
            if name == expr:
                return value
        raise NameError(f"unbound: {expr}")
    match expr:
        case ("let", name, init, body):
            value = evaluate(init, lexical, env)
            return evaluate(body, lexical, ((name, value),) + env)
        case ("fn", parameter, body):
            return Closure(parameter, body, env if lexical else ())
        case ("call", function, argument):
            closure = evaluate(function, lexical, env)
            if not isinstance(closure, Closure):
                raise TypeError("not callable")
            value = evaluate(argument, lexical, env)
            base = closure.saved_env if lexical else env
            return evaluate(closure.body, lexical, ((closure.parameter, value),) + base)
        case _:
            raise ValueError("invalid AST")


def rebinding(definition, caller):
    return ("let", "x", definition,
            ("let", "get", ("fn", "unused", "x"),
             ("let", "x", caller, ("call", "get", 0))))


def escaping(value, parameter, body):
    return ("let", "f", ("let", "x", value, ("fn", parameter, body)),
            ("call", "f", 9))


def result(expr, lexical):
    try:
        return str(evaluate(expr, lexical))
    except NameError as error:
        return str(error)


def test():
    for a in range(-8, 8):
        for b in range(-8, 8):
            expr = rebinding(a, b)
            assert evaluate(expr, True) == a
            assert evaluate(expr, False) == b
    for lexical in [True, False]:
        assert evaluate(escaping(4, "x", "x"), lexical) == 9
        # The argument must be evaluated in the caller's environment.
        expr = ("let", "x", 14,
                ("let", "id", ("fn", "x", "x"),
                 ("let", "x", 46, ("call", "id", "x"))))
        assert evaluate(expr, lexical) == 46
        # A let initializer uses the outer environment.
        assert evaluate(("let", "x", 6, ("let", "x", "x", "x")), lexical) == 6
        try:
            evaluate(("call", 5, 0), lexical)
        except TypeError:
            pass
        else:
            raise AssertionError("integer was callable")
    assert result(escaping(4, "unused", "x"), True) == "4"
    assert result(escaping(4, "unused", "x"), False) == "unbound: x"
    print("512 scope results plus capture, argument, shadowing, and error checks passed.")


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        test()
    elif not sys.argv[1:]:
        for name, expr in [("rebinding", rebinding(3, 8)),
                           ("escaped", escaping(4, "unused", "x")),
                           ("parameter", escaping(4, "x", "x"))]:
            print(f"{name}: lexical={result(expr, True)}; dynamic={result(expr, False)}")
    else:
        raise SystemExit("usage: scoping.py [--test]")
