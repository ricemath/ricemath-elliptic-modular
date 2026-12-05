Implement the assigned root release files and pinned gate workflow.
Read the repository plan and provenance before changing the gate.
Add regression cases for filled DOI metadata and preserve blank owner fields.
Run prerequisite tests and the declared project gate; record outcomes here.
Read plan, provenance, gate and existing release workflow; CITATION.cff needs no edit. Added regression tests first for the missing release step, DOI rejection and push/PR workflow.
Confirmed the four new tests fail before implementation (missing metadata step/files). Added Zenodo metadata, pinned push/PR workflow with rustup installation, and the isolated standard-library release gate step; running focused tests and the full gate.
