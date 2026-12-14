//! Nested lists are represented by an enum, not flattened in advance.
#[derive(Clone)]
enum Node { Atom(&'static str), List(Vec<Node>) }
use Node::{Atom, List};

fn count(tree: &Node, target: &str) -> usize {
    match tree {
        Atom(s) => usize::from(*s == target),
        List(xs) => xs.iter().map(|x| count(x, target)).sum(),
    }
}

#[cfg(test)]
fn oracle(tree: &Node, target: &str) -> usize {
    let mut pending = vec![tree];
    let mut hits = 0;
    while let Some(x) = pending.pop() {
        match x {
            Atom(s) => hits += usize::from(*s == target),
            List(xs) => pending.extend(xs),
        }
    }
    hits
}

#[test]
fn fixtures() {
    let base = [Atom("red"), Atom("blue"), List(vec![]), List(vec![Atom("red")]),
        List(vec![List(vec![Atom("blue")]), Atom("red")])];
    for a in &base { for b in &base { for c in &base { for d in &base {
        let tree = List(vec![a.clone(), List(vec![b.clone(), List(vec![])]),
                             List(vec![c.clone(), d.clone()])]);
        for target in ["red", "blue", "green"] {
            assert_eq!(count(&tree, target), oracle(&tree, target));
        }
    }}}}
}

fn main() {
    let tree = List(vec![Atom("red"), List(vec![Atom("blue"), List(vec![Atom("red")])]),
                         List(vec![]), Atom("red")]);
    println!("red={}", count(&tree, "red"));
}
