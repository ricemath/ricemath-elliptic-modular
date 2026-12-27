I will inspect the release workflows, gate, and Python packaging checks to find wheel build and upload paths.
I will add licence staging and archive validation, wire both into wheel jobs, and add a focused workflow regression test.
I will run only checks for changed files because full gate exceeds available session budget.
