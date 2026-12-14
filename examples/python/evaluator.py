"""Tiny lexical language. ASTs are tuples created by the caller; no parser or host eval."""
import sys
from dataclasses import dataclass

@dataclass(frozen=True)
class Closure:
    name: str
    body: tuple
    env: tuple

def evaluate(expr, env=()):
    match expr:
        case ('int', n): return n
        case ('var', name):
            for key, value in env:
                if key == name:
                    return value
            raise ValueError('unbound')
        case ('fn', name, body): return Closure(name, body, env)
        case ('let', name, rhs, body):
            return evaluate(body, ((name, evaluate(rhs, env)),) + env)
        case ('app', fn, arg):
            closure = evaluate(fn, env)
            if not isinstance(closure, Closure):
                raise ValueError('not a function')
            value = evaluate(arg, env)
            return evaluate(closure.body, ((closure.name, value),) + closure.env)
        case _: raise ValueError('unknown expression')

def example(captured, shadow):
    return ('let', 'x', ('int', captured),
            ('let', 'f', ('fn', 'ignored', ('var', 'x')),
             ('let', 'x', ('int', shadow), ('app', ('var', 'f'), ('var', 'x')))))

def caller_argument():
    return ('let', 'x', ('int', 7),
            ('let', 'f', ('fn', 'x', ('var', 'x')),
             ('let', 'x', ('int', 42), ('app', ('var', 'f'), ('var', 'x')))))

def test():
    for captured in range(-8, 8):
        for shadow in range(-8, 8):
            assert evaluate(example(captured, shadow)) == captured
    assert evaluate(caller_argument()) == 42
    for expr, expected in [(('var', 'missing'), 'unbound'),
                           (('app', ('int', 2), ('int', 0)), 'not a function')]:
        try:
            evaluate(expr)
        except ValueError as exc:
            assert str(exc) == expected
        else:
            raise AssertionError('expected an error')
    print('256 capture fixtures plus application and error checks passed.')

if __name__ == '__main__':
    if '--test' in sys.argv:
        test()
    else:
        print(f'captured={evaluate(example(7, 42))}; argument={evaluate(caller_argument())}')
