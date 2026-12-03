# py-horned-owl

[![PyPI version](https://img.shields.io/pypi/v/py-horned-owl.svg)](https://pypi.org/project/py-horned-owl/)
[![Python versions](https://img.shields.io/pypi/pyversions/py-horned-owl.svg)](https://pypi.org/project/py-horned-owl/)
[![PyPI downloads](https://img.shields.io/pypi/dm/py-horned-owl.svg)](https://pypistats.org/packages/py-horned-owl)
[![CI](https://github.com/ontology-tools/py-horned-owl/actions/workflows/CI.yaml/badge.svg?branch=main)](https://github.com/ontology-tools/py-horned-owl/actions/workflows/CI.yaml)
[![Documentation](https://img.shields.io/badge/docs-stable-blue.svg)](https://ontology-tools.github.io/py-horned-owl/)
[![License: LGPL v3+](https://img.shields.io/badge/license-LGPL--3.0--or--later-blue.svg)](https://github.com/ontology-tools/py-horned-owl/blob/main/COPYING.lesser)
[![DOI](https://img.shields.io/badge/DOI-10.4230%2FTGDK.2.2.9-blue.svg)](https://doi.org/10.4230/TGDK.2.2.9)

*py-horned-owl* is a library for processing and manipulating documents written using the Web Ontology Language (OWL). It is a bridge from [horned-owl](https://github.com/phillord/horned-owl/) to Python using [PyO3](https://pyo3.rs) allowing parsing, querying and serialising ontologies at Rust speed.


## Installation

### Published version
Pre-built wheels are available for Linux, macOS and Windows on Python 3.10 and newer:

```console
pip install py-horned-owl
```

### From sources
To build from source you need [Rust](https://www.rust-lang.org/tools/install) and [uv](https://docs.astral.sh/uv/).

```console
git clone https://github.com/ontology-tools/py-horned-owl.git
cd py-horned-owl
make dev     # build and install into .venv (maturin develop --generate-stubs)
make tests   # run the Rust and Python test suites
make lib     # build a release wheel into target/wheels/
```


## Usage

The library parses every OWL serialization that horned-owl supports. The serialization is inferred from the file extension or the content, or you can pass it explicitly (e.g. `open_ontology(text, "omn")`):

| Serialization | `serialization` value | Typical extension |
| --- | --- | --- |
| RDF/XML | `"rdf"` (or `"owl"`) | `.owl`, `.rdf` |
| OWL/XML | `"owx"` | `.owx` |
| OWL Functional Syntax | `"ofn"` | `.ofn` |
| OWL 2 Manchester Syntax | `"omn"` | `.omn` |
| OBO flat file | `"obo"` | `.obo` |

Other RDF serializations recognised by [oxrdfio](https://docs.rs/oxrdfio/) (Turtle, N-Triples, and so on) are accepted by their extension. The same values work for `save_to_string` and `save_to_file`. For anything not listed here, [ROBOT](http://robot.obolibrary.org/)'s `robot convert` can transform an ontology into one of the above.

```python
from pyhornedowl import Ontology
from pyhornedowl.model import SubClassOf

onto = Ontology()  # Or open_ontology("family.owl").
onto.add_prefix_mapping("ex", "https://example.org/")
child, person = onto.class_("ex:Child"), onto.class_("ex:Person")
onto.add_axiom(SubClassOf(child, person))
onto.declare(child)
onto.set_label(child, "Child")

print(onto.signature().classes())  # All used classes, including undeclared ones.
print(onto.get_classes())         # Declared Class objects.
for axiom in onto.query_components(SubClassOf, including=child):
    print(axiom.serialize())      # Functional syntax; also accepts "omn".

onto.save_to_file("family.ofn")
```

`get_annotations(entity, property=None)` returns model values, retaining
language tags and datatypes. `get_label(entity, ["en", ""])` chooses a label
by language preference; its default is untagged labels only.

Beyond reading and writing, the library can check an ontology against the OWL 2
profiles (`pyhornedowl.profile.check_profile`, `conformant_profiles`) and offers
a reasoner interface (`pyhornedowl.reasoning`) with a built-in structural
reasoner and support for external horned-owl reasoners.

For more information please visit the [documentation](https://ontology-tools.github.io/py-horned-owl/). 


## Citing 
Phillip Lord, Björn Gehrke, Martin Larralde, Janna Hastings, Filippo De Bortoli, James A. Overton, James P. Balhoff, and Jennifer Warrender. Horned-OWL: Flying Further and Faster with Ontologies. In Special Issue on Resources for Graph Data and Knowledge. Transactions on Graph Data and Knowledge (TGDK), Volume 2, Issue 2, pp. 9:1-9:14, Schloss Dagstuhl – Leibniz-Zentrum für Informatik (2024) https://doi.org/10.4230/TGDK.2.2.9
