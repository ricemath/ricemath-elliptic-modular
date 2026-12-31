// Assistant checker rejection cases, independent of a compiled Python extension.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const script = `
import importlib.util
from collections import namedtuple
from pathlib import Path
from dataclasses import make_dataclass
from math import sin
from types import ModuleType
spec = importlib.util.spec_from_file_location('assistant_check', Path('tools/check_assistant.py'))
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)
def sample(x: float) -> float:
    return x + 1
functions = {'sample': sample}
entry = {
    'function': 'sample', 'summary': 'Next number in a sequence',
    'other_names': ['successor', 'next number'], 'group': 'numbers',
    'whole_task': True, 'inputs': [{'name': 'x', 'unit': '1', 'meaning': 'Input number'}],
    'outputs': [{'name': 'value', 'unit': '1', 'meaning': 'Next number'}], 'forms': [],
    'example': {'arguments': {'x': 1}, 'result': 2}, 'source': 'definition'
}
data = {'library': 'sample', 'groups': [{'id': 'numbers', 'title': 'Numbers'}],
        'functions': [entry]}
questions = [['What is the next number?', 'sample']] * 20
assert checker.check(data, questions, functions) == []
assert checker.self_test(data, questions, functions) == []
entry['example']['result'] = 3
assert 'sample: the example gives 2' in checker.check(data, questions, functions)
entry['example']['result'] = 2
assert 'sample: no entry' in checker.check(dict(data, functions=[]), questions, functions)
assert checker.search([entry], 'next number') == ['sample']
assert checker.search([entry], 'zzz') == []
package = ModuleType('sample')
package.sample = sample
package.sample_f32 = sample
package.sin = sin
assert set(checker.public(package)) == {'sample', 'sin'}
record = make_dataclass('Record', [('value', float)])
assert checker.simple(record(2.0)) == {'value': 2.0}
tuple_record = namedtuple('TupleRecord', ['value'])
assert checker.simple(tuple_record(record(2.0))) == {'value': {'value': 2.0}}
assert checker.build(list[complex], [{'real': 1, 'imag': 2}]) == [complex(1, 2)]
assert checker.build(None, {'real': 1, 'imag': 2}) == complex(1, 2)
assert checker.build(complex, {'real': 0.3, 'imag': 0.1}) == complex(0.3, 0.1)
assert checker.simple(complex(1, 2)) == {'real': 1, 'imag': 2}
assert checker.same({'x': [1.0]}, {'x': [1.0 + 1e-14]})
assert not checker.same({'x': [1.0]}, {'x': [2.0]})
`;
const result = spawnSync("python3", ["-I", "-c", script], {
  cwd: fileURLToPath(new URL("..", import.meta.url)),
  encoding: "utf8",
  timeout: 10000,
});
assert.equal(result.error, undefined);
assert.equal(result.status, 0, result.stdout + result.stderr);
console.log("assistant checker rejection tests: good");
