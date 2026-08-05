# REMAP Industrial PhD & Research Partnership Prospectus

## Executive opportunity

REMAP is a working research artefact for studying how ordinary users can perform consequential spreadsheet transformations with less risk. Its initial use case is mark transfer: matching the correct student across differently structured workbooks, reviewing uncertainty, and changing only the intended destination cells.

The proposed PhD direction is to develop and evaluate **dependable, explainable, human-in-the-loop tools for high-consequence spreadsheet work**. An industrial or university partner can help turn this foundation into rigorous research with practical educational impact.

> **Status:** This is a prospective research programme. It does not represent a current PhD enrolment, university affiliation, grant award, ethics approval, or sponsor.

## The problem

Spreadsheet-based administrative work often combines sensitive data, changing templates, manual copying, and limited technical support. Small structural changes—moved columns, reordered rows, inconsistent identifiers, duplicate keys, or pre-filled destination cells—can make positional copy-and-paste unsafe. Full automation is also risky when identity linkage is uncertain.

REMAP provides a concrete platform for investigating the space between manual work and opaque automation: local processing, semantic configuration, visible uncertainty, explicit consent, recoverable writes, and verification.

## Proposed research questions

1. Which interface explanations help non-technical users correctly understand exact, possible, duplicate, and unmatched record links?
2. How should match confidence be calibrated and communicated so that users neither over-trust nor ignore decision support?
3. Which safety gates reduce consequential spreadsheet errors without creating excessive friction or habituation?
4. How effectively can header-based semantic profiles remain robust as real institutional templates evolve?
5. What evidence and audit mechanisms make local-first spreadsheet transformations trustworthy to users and organisations?
6. How do accessibility, language, and prior spreadsheet experience affect safe review and decision quality?

## Proposed work packages

<table width="100%">
  <tr>
    <th align="left">Work package</th>
    <th align="left">Focus</th>
    <th align="left">Indicative outputs</th>
  </tr>
  <tr>
    <td><strong>WP1 · Problem characterisation</strong></td>
    <td>Map spreadsheet transfer practices, failure modes, constraints, and user mental models.</td>
    <td>Taxonomy, requirements, synthetic benchmark scenarios.</td>
  </tr>
  <tr>
    <td><strong>WP2 · Explainable linkage</strong></td>
    <td>Design interpretable identity-matching and uncertainty explanations.</td>
    <td>Algorithms, calibration experiments, review interfaces.</td>
  </tr>
  <tr>
    <td><strong>WP3 · Usable safety</strong></td>
    <td>Study previews, consent, backups, verification, and recovery as one interaction system.</td>
    <td>Design patterns, controlled studies, validated prototypes.</td>
  </tr>
  <tr>
    <td><strong>WP4 · Inclusive deployment</strong></td>
    <td>Evaluate language, accessibility, cross-platform use, and institutional governance.</td>
    <td>Accessibility guidance, multilingual design evidence, deployment framework.</td>
  </tr>
  <tr>
    <td><strong>WP5 · Translation and impact</strong></td>
    <td>Turn findings into maintainable software and reusable research assets.</td>
    <td>REMAP releases, publications, synthetic datasets, partner reports.</td>
  </tr>
</table>

## Methodology

The programme can combine qualitative fieldwork, participatory design, controlled usability studies, benchmark-based algorithm evaluation, software verification, and longitudinal institutional pilots. Exact methods and sample sizes should be defined with supervisors and approved through the relevant ethics process before participant recruitment or data collection.

Potential evaluation measures include linkage precision/recall on approved benchmarks, decision accuracy, false-acceptance and false-rejection rates, task completion time, recovery success, perceived workload, calibrated trust, accessibility outcomes, and workbook-fidelity checks.

## Ethics and data governance

- Default to synthetic or de-identified benchmark workbooks.
- Process operational workbooks locally; do not make cloud transfer a research prerequisite.
- Obtain institutional approval, informed consent, and data-processing agreements where applicable.
- Minimise collection and retention; separate research records from operational spreadsheets.
- Never publish identifiable student data, grades, institutional exports, or workbook backups.
- Treat algorithmic suggestions as decision support, not autonomous authority over academic records.

## Existing research artefact

The current REMAP prototype contributes a non-trivial starting point:

- Rust-based workbook analysis and write pipeline.
- Header-name profiles that tolerate changed filenames, column positions, and row order.
- Exact matching plus optional, review-only possible matches.
- Duplicate blocking and explicit consent before overwriting existing values.
- Destination backup, atomic-style save workflow, reopen, and value verification.
- No account, analytics, telemetry, or cloud upload requirement.
- Cross-platform packaging and automated validation infrastructure.

## Partnership models

<table width="100%">
  <tr>
    <td width="25%"><strong>Funded PhD</strong><br/>University scholarship or studentship with relevant supervision.</td>
    <td width="25%"><strong>Industrial doctorate</strong><br/>Joint academic–industry sponsorship and co-defined applied research.</td>
    <td width="25%"><strong>Research grant</strong><br/>A collaborative proposal with REMAP as the implementation and evaluation platform.</td>
    <td width="25%"><strong>Pilot partner</strong><br/>An approved, privacy-safe environment for co-design and evaluation.</td>
  </tr>
</table>

Useful partner expertise includes HCI, dependable software, record linkage, educational technology, data governance, accessibility, responsible AI, and spreadsheet systems.

## What support would accelerate the work

- Tuition, stipend, research costs, and conference/publication support for a PhD.
- Academic supervision and help developing a rigorous proposal.
- Code-signing certificates, independent security/accessibility reviews, and test infrastructure.
- Access to ethically approved participants and synthetic or governed datasets.
- Domain mentorship from education administrators and spreadsheet-platform specialists.

## Start a conversation

Use the repository’s [funding enquiry form](https://github.com/the-sudipta/remap/issues/new?template=funding.yml) and request a private contact route. Do not include confidential research proposals, personal documents, unpublished institutional information, or financial details in a public issue.
