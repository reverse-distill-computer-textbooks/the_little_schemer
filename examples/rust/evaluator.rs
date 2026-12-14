//! Tiny closed AST with lexical closures; no host-language evaluation.
#[derive(Clone)]
enum Expr {
    Int(i64), Var(&'static str), Fn(&'static str, Box<Expr>),
    Let(&'static str, Box<Expr>, Box<Expr>), App(Box<Expr>, Box<Expr>),
}
use Expr::*;
type Env = Vec<(&'static str, Value)>;
#[derive(Clone)]
enum Value { Number(i64), Closure(&'static str, Expr, Env) }

fn evaluate(expr: &Expr, env: &Env) -> Result<Value, &'static str> {
    match expr {
        Int(n) => Ok(Value::Number(*n)),
        Var(name) => env.iter().rev().find(|(key, _)| key == name)
            .map(|(_, value)| value.clone()).ok_or("unbound"),
        Fn(name, body) => Ok(Value::Closure(name, (**body).clone(), env.clone())),
        Let(name, rhs, body) => {
            let value = evaluate(rhs, env)?;
            let mut local = env.clone();
            local.push((name, value));
            evaluate(body, &local)
        }
        App(fun, arg) => {
            let Value::Closure(name, body, mut captured) = evaluate(fun, env)?
                else { return Err("not a function"); };
            captured.push((name, evaluate(arg, env)?));
            evaluate(&body, &captured)
        }
    }
}
fn let_in(name: &'static str, rhs: Expr, body: Expr) -> Expr {
    Let(name, Box::new(rhs), Box::new(body))
}
fn program(captured: i64, shadow: i64, parameter: bool) -> Expr {
    let arg = if parameter { "x" } else { "ignored" };
    let call = App(Box::new(Var("f")), Box::new(Var("x")));
    let fun = Fn(arg, Box::new(Var("x")));
    let_in("x", Int(captured), let_in("f", fun, let_in("x", Int(shadow), call)))
}
fn integer(expr: Expr) -> i64 {
    match evaluate(&expr, &vec![]) {
        Ok(Value::Number(n)) => n,
        _ => panic!("expected a number"),
    }
}
#[test]
fn fixtures() {
    for captured in -8..8 {
        for shadow in -8..8 {
            assert_eq!(integer(program(captured, shadow, false)), captured);
        }
    }
    assert_eq!(integer(program(7, 42, true)), 42);
    assert!(matches!(evaluate(&Var("missing"), &vec![]), Err("unbound")));
    let bad = App(Box::new(Int(2)), Box::new(Int(0)));
    assert!(matches!(evaluate(&bad, &vec![]), Err("not a function")));
}
fn main() {
    println!("captured={}; argument={}", integer(program(7, 42, false)),
             integer(program(7, 42, true)));
}
