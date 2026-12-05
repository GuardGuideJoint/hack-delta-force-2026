.PHONY: test run install

install:
	pip install -e .

test:
	PYTHONPATH=src python -m unittest discover -s tests -v

run:
	python -m hack_delta_force_2026 --list
# page-hq2j-06e961
