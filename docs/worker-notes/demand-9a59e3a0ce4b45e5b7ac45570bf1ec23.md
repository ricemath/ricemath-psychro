I will inspect the retained Java packaging changes and the two review findings.
I will keep fixes inside the permitted task paths and preserve the existing acceptance criteria.
I will run focused checks, then the offline project gate, and record the observed results.
The retained POM checker introduces 12 Ruff violations and breaks the exact lint baseline; I will move it into java/ and make it lint clean without weakening the baseline.
