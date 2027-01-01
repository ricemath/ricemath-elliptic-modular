"""Scenarios of features/pyo3_parity.feature (one test per scenario, named after it).

pytest-bdd is not installed on the gate host and the gate is offline, so each scenario is a plain
pytest test; test_bdd_pyo3_package.test_every_scenario_has_a_test keeps the feature file and the
tests here in step.
"""

import ast
import inspect
import pathlib
from collections.abc import Callable

from pyrmathellipticmodular import _errors, _functions
from test_bdd_pyo3_package import load_native_pyo3

PACKAGE = pathlib.Path(__file__).resolve().parents[1] / "pyrmathellipticmodular"
# Arguments that the ctypes layer rejects or that give a library error, for every parameter.
BAD_VALUES = (float("nan"), float("inf"), -float("inf"), 2.0, -1e300, "x", b"1", None, [1.0])


def shape(function: Callable) -> list[tuple[str, object, object]]:
    """Name, kind and default of each parameter of a function."""
    parameters = inspect.signature(function).parameters.values()
    return [(p.name, p.kind, p.default) for p in parameters]


def outcome(function: Callable, *args: object, **kwargs: object) -> str:
    """Return the exception class name of a call, or ok."""
    native = load_native_pyo3()
    expected = (TypeError, ValueError, ArithmeticError, _errors.EllipticModularError)
    try:
        function(*args, **kwargs)
    except (*expected, native.EllipticModularError) as error:
        return type(error).__name__
    return "ok"


def stub_functions(name: str) -> dict[str, ast.FunctionDef]:
    """Return the function definitions of a stub file of the package."""
    tree = ast.parse((PACKAGE / name).read_text())
    found: dict[str, ast.FunctionDef] = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            found.setdefault(node.name, node)  # the plain signature comes first, overloads after
    return found


def test_public_names_and_signatures_match() -> None:
    """Given both layers, when public names are compared, then signatures are equal."""
    native = load_native_pyo3()
    assert len(_functions.EXPORTED) == 2 * len(_functions.FUNCTIONS)
    for name, function in _functions.EXPORTED.items():
        ours = getattr(native, name, None)
        assert callable(ours), f"_native_pyo3 has no function {name}"
        assert shape(ours) == shape(function), name
        assert all(
            p.default is inspect.Parameter.empty
            for p in inspect.signature(ours).parameters.values()
        )
    helpers = {"error_kind_name", "raise_status", "raise_rust_error", "ErrorDetail", "Kind"}
    functions = {
        n
        for n in dir(native)
        if not n.startswith("_") and inspect.isbuiltin(getattr(native, n)) and n not in helpers
    }
    assert functions == set(_functions.EXPORTED)


def test_same_error_classes_on_bad_input() -> None:
    """Given each function, when called with rejected inputs, then the error class is equal."""
    native = load_native_pyo3()
    for name, function in _functions.EXPORTED.items():
        ours = getattr(native, name)
        count = len(inspect.signature(function).parameters)
        for value in BAD_VALUES:
            args = [value] * count
            assert outcome(ours, *args) == outcome(function, *args), (name, value)
            # One bad argument in each position, the others valid.
            for position in range(count):
                mixed: list[object] = [0.25] * count
                mixed[position] = value
                assert outcome(ours, *mixed) == outcome(function, *mixed), (name, value, position)
        # A wrong number of arguments and an unknown keyword.
        assert outcome(ours) == outcome(function) == "TypeError"
        assert outcome(ours, *[0.25] * (count + 1)) == outcome(function, *[0.25] * (count + 1))
        assert outcome(ours, *[0.25] * count, nope=1) == outcome(function, *[0.25] * count, nope=1)


def test_stubs_match_the_module() -> None:
    """Given the .pyi stubs, when compared with the module, then each signature has a stub."""
    native = load_native_pyo3()
    stubs = stub_functions("_native_pyo3.pyi")
    package_stubs = stub_functions("__init__.pyi")
    for name, function in _functions.EXPORTED.items():
        signature = inspect.signature(function)
        expected = [(p.name, p.annotation.__name__) for p in signature.parameters.values()]
        for stub in (stubs[name], package_stubs[name]):
            args = stub.args
            assert not args.defaults, name
            assert not args.kwonlyargs, name
            assert args.vararg is None, name
            annotations = [a.annotation for a in args.args]
            assert all(a is not None for a in annotations), name
            assert stub.returns is not None, name
            unparsed = [ast.unparse(a) for a in annotations if a is not None]
            if stub is package_stubs[name]:
                # The package accepts checked number forms; the compiled ABI stays float-only.
                unparsed = [
                    "float" if annotation == "_Real" else annotation for annotation in unparsed
                ]
            names = [a.arg for a in args.args]
            assert list(zip(names, unparsed, strict=True)) == expected, name
            assert ast.unparse(stub.returns) == signature.return_annotation.__name__, name
        assert [p.name for p in inspect.signature(getattr(native, name)).parameters.values()] == [
            a.arg for a in stubs[name].args.args
        ]
