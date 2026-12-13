<h1 align="center">Thermo Proteome Discoverer - Proteomics Data Analysis Platform on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-0a7ea4?style=flat&labelColor=555" alt="Version 2026.1"></p>

<p align="center"><i>Thermo Proteome Discoverer - mass spectrometry analysis, peptide identification, label-free quantification, PTM analysis</i></p>

<p align="center"><img src="./assets/cover.png" alt="Thermo Proteome Discoverer on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Download and Install</h2>

<p align="center">
  <a href="https://putrastewart.github.io/thermo-proteome-discoverer/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Thermo Proteome Discoverer

Thermo Proteome Discoverer is mass spectrometry data analysis software from Thermo Fisher Scientific for proteomics workflows. It processes raw LC-MS files to identify peptides and proteins, performs label-free quantification, and analyzes post-translational modifications on Windows workstations and servers.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | 4 cores, 2.5 GHz | 8 cores or more, 3.0 GHz+ |
| RAM | 16 GB | 32 GB or more |
| GPU or network | No dedicated GPU required | Network share for raw data storage |
| Storage | 50 GB free space | 500 GB SSD for raw files and results |
| Product-specific | Proteome Discoverer 3.x with a valid license | SEQUEST HT and Percolator nodes licensed for large batches |
​
## Recipes
​
### Recipe 1: Import raw LC-MS files into a processing workflow

Load .raw instrument files so the processing workflow can run search and filtering.

1. Open Proteome Discoverer and create a new study with File > New Study.
2. Click Add Files and select the .raw files from the Thermo instrument folder.
3. Drag the files into the input file pane of the Processing Workflow tab.
4. Confirm the correct FASTA database is attached under the Search node.

**Gotcha:** Raw files from a newer instrument firmware may not load until you update to a matching Proteome Discoverer version.

### Recipe 2: Run a SEQUEST HT database search

Identify peptides by matching spectra against a FASTA protein database.

1. Open the Processing Workflow and double-click the SEQUEST HT node.
2. Set the FASTA file, enzyme, and precursor and fragment mass tolerances.
3. Enable dynamic modifications such as Oxidation (M) and static Carbamidomethyl (C).
4. Click Run to submit the workflow and monitor progress in the Job Queue.

**Gotcha:** A wrong FASTA decoy setting silently inflates the false discovery rate, so verify the target-decoy option before running.

### Recipe 3: Filter results with the Percolator node

Apply q-value filtering to keep confident peptide spectrum matches.

1. Add the Percolator node after SEQUEST HT in the Processing Workflow.
2. Double-click Percolator and set the strict and relaxed FDR thresholds, for example 0.01 and 0.05.
3. Choose the target and decoy protein database tags used by your FASTA file.
4. Run the workflow and check the percolator score columns in the result file.

**Gotcha:** Percolator needs enough spectra to train; very small runs may fail validation and fall back to no filtering.

### Recipe 4: Set up label-free quantification between samples
​
Compare peptide abundances across conditions without isotopic labels.

1. Open the Consensus Workflow and add the Label-Free Quantification node.
2. Assign each raw file to a sample and condition in the Study Definition.
3. Configure the Precursor Ions Quantifier with mass tolerance and retention time alignment settings.
4. Run the consensus workflow and inspect ratios in the protein and peptide tables.

**Gotcha:** Missing values are common in label-free data, so set the imputation and normalization options before comparing conditions.

### Recipe 5: Analyze post-translational modifications

Detect and localize modifications such as phosphorylation on identified peptides.

1. Open the Processing Workflow and edit the SEQUEST HT node modifications list.
2. Add Phospho (ST) and Phospho (Y) as dynamic modifications.
3. Add the ptmRS or IMP-ptmRS node after the search node.
4. Run the workflow and review modification site localization scores in the results.

**Gotcha:** ptmRS needs confident site-determining ions, so low-scoring spectra can return ambiguous localization even at high peptide confidence.

### Recipe 6: Export results to Excel and mzIdentML

Produce shareable result tables for reporting or downstream tools.

1. Open the finished result file and select the protein or peptide table.
2. Right-click and choose Export > To Excel to write an .xlsx report.
3. To move data to other tools, choose Export > To mzIdentML and save the .mzid file.
4. Confirm the export includes the columns and filters currently applied to the view.

**Gotcha:** Only rows visible after your current filters are exported, so clear filters first if you need the full result set.

## FAQ

### How do I update the FASTA database used in an existing workflow?

Open the SEQUEST HT node, click the FASTA file field, browse to the new .fasta file, and re-run the workflow so the search uses the updated database.

### Why does my processing job stay in the queue and never start?

The license server or local license may be unavailable, or the Job Queue is paused. Check the license status under Help and resume the queue from the Job Queue tab.

### Can I run Proteome Discoverer on a server without a local instrument?

Yes. Raw files can be copied to the server and processed offline, but you need a valid license and enough storage for the raw and result files.

### How do I compare protein abundances between two conditions?

Use the Label-Free Quantification node in the Consensus Workflow, define samples and conditions in the Study Definition, then review the ratio and p-value columns in the protein table.

## Notes

Thermo Proteome Discoverer and SEQUEST are trademarks of Thermo Fisher Scientific. Feature names, node names, and file formats referenced here belong to their respective owners. Verify licensing and version-specific behavior with Thermo Fisher documentation before deploying in production.

<!-- m:1959f51217 -->
