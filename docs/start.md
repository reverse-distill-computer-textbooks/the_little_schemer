# Start here

This independent companion follows the fourth edition of Daniel P. Friedman and Matthias Felleisen's *The Little Schemer* (MIT Press, ISBN 978-0-262-56099-3). The [publisher dates release to December 21, 1995](https://mitpress.mit.edu/9780262560993/the-little-schemer/). The [coauthor's contents](https://felleisen.org/matthias/BTLS-toc.html) list ten chapters and an Intermission, with no numbered sections. Subheadings here organize the topics for study; they aren't additional sections from the source.

![Nested lists contain atoms and further lists](../images/nested.svg)

## Study the shape before the code

Open the [chapter index](../CHAPTERS.md). For each recursive procedure, write down what decreases on every recursive call and what is returned at the smallest input. Run the examples, then change the input to check whether your explanation predicts the new result.

## Nested list lab

Count the appearances of a selected leaf in a nested list. A branch can be empty, and a match below a branch counts just as much as a match at the surface. The explicit stack in the test oracle traverses the same data without relying on recursive calls.

- [Python source](../examples/python/nested.py)
- [Rust source](../examples/rust/nested.rs)

## Evaluator lab

A tiny lexical evaluator takes a structured expression and returns a value. A closure retains the environment in which it was created; a caller can shadow a name without changing its value inside that closure. The evaluator models a few forms only and never sends input to the host evaluator.

- [Python source](../examples/python/evaluator.py)
- [Rust source](../examples/rust/evaluator.rs)
