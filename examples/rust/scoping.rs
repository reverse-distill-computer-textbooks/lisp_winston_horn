//! A constructed-AST interpreter, not an emulator of any historical Lisp dialect.
use std::rc::Rc;

#[derive(Clone)]
enum Expr {
    Int(i64),
    Var(&'static str),
    Let(&'static str, Box<Expr>, Box<Expr>),
    Fun(&'static str, Box<Expr>),
    Call(Box<Expr>, Box<Expr>),
}

type Env = Option<Rc<Binding>>;

struct Binding {
    name: &'static str,
    value: Value,
    parent: Env,
}

#[derive(Clone)]
enum Value {
    Int(i64),
    Function(&'static str, Box<Expr>, Env),
}

fn extend(env: &Env, name: &'static str, value: Value) -> Env {
    Some(Rc::new(Binding { name, value, parent: env.clone() }))
}

fn evaluate(expr: &Expr, lexical: bool, env: &Env) -> Result<Value, String> {
    match expr {
        Expr::Int(n) => Ok(Value::Int(*n)),
        Expr::Var(name) => {
            let mut at = env.as_deref();
            while let Some(binding) = at {
                if *name == binding.name {
                    return Ok(binding.value.clone());
                }
                at = binding.parent.as_deref();
            }
            Err(format!("unbound: {name}"))
        }
        Expr::Let(name, init, body) => {
            let value = evaluate(init, lexical, env)?;
            evaluate(body, lexical, &extend(env, name, value))
        }
        Expr::Fun(name, body) => {
            let saved = if lexical { env.clone() } else { None };
            Ok(Value::Function(name, body.clone(), saved))
        }
        Expr::Call(function, argument) => {
            let Value::Function(parameter, body, saved) = evaluate(function, lexical, env)?
            else {
                return Err(String::from("not callable"));
            };
            let value = evaluate(argument, lexical, env)?;
            let base = if lexical { &saved } else { env };
            evaluate(&body, lexical, &extend(base, parameter, value))
        }
    }
}

fn bind(name: &'static str, init: Expr, body: Expr) -> Expr {
    Expr::Let(name, Box::new(init), Box::new(body))
}

fn fun(name: &'static str, body: Expr) -> Expr {
    Expr::Fun(name, Box::new(body))
}

fn call(function: Expr, argument: Expr) -> Expr {
    Expr::Call(Box::new(function), Box::new(argument))
}

fn rebinding(definition: i64, caller: i64) -> Expr {
    use Expr::{Int, Var};
    bind("x", Int(definition),
         bind("get", fun("unused", Var("x")),
              bind("x", Int(caller), call(Var("get"), Int(0)))))
}

fn escaping(value: i64, parameter: &'static str, body: &'static str) -> Expr {
    use Expr::{Int, Var};
    bind("f", bind("x", Int(value), fun(parameter, Var(body))),
         call(Var("f"), Int(9)))
}

fn result(expr: &Expr, lexical: bool) -> String {
    match evaluate(expr, lexical, &None) {
        Ok(Value::Int(n)) => n.to_string(),
        Ok(Value::Function(..)) => String::from("<function>"),
        Err(message) => message,
    }
}

fn verify_scopes() {
    use Expr::{Int, Var};
    for a in -8..8 {
        for b in -8..8 {
            let expr = rebinding(a, b);
            assert_eq!(result(&expr, true), a.to_string());
            assert_eq!(result(&expr, false), b.to_string());
        }
    }
    for lexical in [true, false] {
        assert_eq!(result(&escaping(4, "x", "x"), lexical), "9");
        let expr = bind("x", Int(14),
                        bind("id", fun("x", Var("x")),
                             bind("x", Int(46), call(Var("id"), Var("x")))));
        assert_eq!(result(&expr, lexical), "46");
        assert_eq!(result(&bind("x", Int(6), bind("x", Var("x"), Var("x"))), lexical), "6");
        assert_eq!(result(&call(Int(5), Int(0)), lexical), "not callable");
    }
    let escaped = escaping(4, "unused", "x");
    assert_eq!(result(&escaped, true), "4");
    assert_eq!(result(&escaped, false), "unbound: x");
}

#[test]
fn scopes() {
    verify_scopes();
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => {
            for (name, expr) in [("rebinding", rebinding(3, 8)),
                                 ("escaped", escaping(4, "unused", "x")),
                                 ("parameter", escaping(4, "x", "x"))] {
                println!("{name}: lexical={}; dynamic={}", result(&expr, true), result(&expr, false));
            }
        }
        [arg] if arg == "--test" => {
            verify_scopes();
            println!("512 scope results plus capture, argument, shadowing, and error checks passed.");
        }
        _ => {
            eprintln!("usage: scoping [--test]");
            std::process::exit(2);
        }
    }
}
