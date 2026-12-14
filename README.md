# The Little Schemer: study guide

Original study notes for the [MIT Press fourth edition](https://mitpress.mit.edu/9780262560993/the-little-schemer/) of Daniel P. Friedman and Matthias Felleisen's *The Little Schemer*, ISBN 9780262560993. Ten chapters and an Intermission follow the [coauthor's contents](https://felleisen.org/matthias/BTLS-toc.html). The examples and review questions are original, not a transcription of the book's dialogue.

Start with the [chapter index](CHAPTERS.md). To use the searchable reader, run `python3 -m http.server 8000` in the repository root and open http://localhost:8000. The reader uses CDN assets; Markdown files and lab code are also available directly. This private repository does not have a public Pages deployment.

## Test the paired labs

```sh
for lab in nested evaluator; do
  python3 examples/python/$lab.py
  python3 examples/python/$lab.py --test
  rustc --edition 2021 examples/rust/$lab.rs -o /tmp/schemer-$lab
  /tmp/schemer-$lab
  rustc --edition 2021 --test examples/rust/$lab.rs -o /tmp/schemer-$lab-test
  /tmp/schemer-$lab-test
done
```

The [license](LICENSE) applies only to this companion's original code, notes, and diagram.
