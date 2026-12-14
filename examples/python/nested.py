"""Nested tuples are lists, and strings are atoms."""
from itertools import product
import sys

def count(tree, target):
    if isinstance(tree, str):
        return int(tree == target)
    return sum(count(child, target) for child in tree)

def oracle(tree, target):
    pending, hits = [tree], 0
    while pending:
        child = pending.pop()
        if isinstance(child, str):
            hits += child == target
        else:
            pending.extend(child)
    return hits

def test():
    base = ('red', 'blue', (), ('red',), (('blue',), 'red'))
    for a, b, c, d in product(base, repeat=4):
        tree = (a, (b, ()), (c, d))
        for target in ('red', 'blue', 'green'):
            assert count(tree, target) == oracle(tree, target)
    print('1875 nested counts matched.')

if __name__ == '__main__':
    if '--test' in sys.argv:
        test()
    else:
        print(f"red={count(('red', ('blue', ('red',)), (), 'red'), 'red')}")
