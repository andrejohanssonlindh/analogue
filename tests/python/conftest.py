"""Collection order: tests that summarise other tests' reports run after them.

test_p5_oversampling reads reports/filter-{linear,selfosc,fm,solver}.json, which the
other P5 tests regenerate; alphabetical order would summarise stale files."""

SUMMARISERS = ("test_p5_oversampling.py",)


def pytest_collection_modifyitems(config, items):
    items.sort(key=lambda it: it.path.name in SUMMARISERS)
