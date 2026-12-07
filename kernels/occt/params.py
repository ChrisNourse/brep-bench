"""A parameterized case's numbers (a prototype): the harness gives an instance of the case's
parameters as one JSON object in BREP_BENCH_PARAMS; a name it does not give keeps the case's own
value, so with nothing set an implementation builds the public instance, as it always did."""
import json
import os

_GIVEN = json.loads(os.environ.get("BREP_BENCH_PARAMS") or "{}")


def param(name, default):
    return float(_GIVEN.get(name, default))
