<h1 align="center">Mango - Reference Library Manager on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-7c3aed?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><i>Mango - citation graph, bibliography manager, reference library, RIS import, BibTeX export</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Mango on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 PowerShell Setup Button</h2>

<p align="center">
  <a href="https://foxbitteam81.github.io/mango/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Mango

Mango is a Windows desktop application from the Mango project for importing, annotating, and exporting reference libraries. It builds citation graphs from imported records and supports standard bibliography formats, giving researchers a local workspace for organizing sources and their connections.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz |
| RAM | 4 GB | 8 GB or more |
| Network | Not required for local libraries | Internet access for metadata lookup |
| Storage | 500 MB free | 2 GB free for large libraries |
| Library size | Up to 5,000 records | 50,000+ records with graph view |

## Recipes

### Recipe N: Import a RIS file into a new library

Load an existing reference collection so you can work with it in Mango.

1. Open Mango and choose **File > New Library**.
2. Name the library and pick a save location.
3. Select **File > Import > RIS File**.
4. Choose your `.ris` file and confirm the field mapping dialog.
5. Review the imported records in the main list view.

**Gotcha:** RIS files with non-standard tags can drop author fields, so check the import preview before confirming.

### Recipe 2: Build a citation graph from imported records

Generate the graph view so you can see how sources reference each other.

1. Open a library with imported records.
2. Switch to the **Graph** tab in the main window.
3. Click **Build Graph** and choose your citation source field.
4. Adjust the depth slider to expand or collapse linked nodes.
5. Right-click any node to inspect its incoming and outgoing citations.

**Gotcha:** Records without a DOI or citation key will appear as isolated nodes and cannot be linked automatically.

### Recipe 3: Annotate a record with tags and notes

Attach your own labels and comments to a source for later filtering.

1. Select a record in the library list.
2. Open the **Details** panel on the right.
3. Add tags in the **Tags** field, separated by commas.
4. Write notes in the **Annotation** box.
5. Press **Save** or click another record to commit changes.

**Gotcha:** Tags are case-insensitive for filtering but stored as typed, so keep a consistent naming habit.
​
### Recipe 4: Export a bibliography to BibTeX

Produce a `.bib` file for use in a LaTeX or Word workflow.

1. Select the records you want, or press **Ctrl+A** for all.
2. Choose **File > Export > BibTeX**.
3. Pick a citation key pattern in the export dialog.
4. Select the output folder and click **Export**.
5. Open the saved `.bib` file to verify entry formatting.
​
**Gotcha:** Duplicate citation keys across records will collide in the output file, so resolve duplicates first.

### Recipe 5: Merge duplicate references

Clean up a library that has imported duplicates from multiple sources.

1. Choose **Tools > Find Duplicates**.
2. Review the candidate pairs Mango proposes.
3. Select **Merge** on each confirmed pair, choosing the master record.
4. Confirm the field-level merge in the dialog.
5. Re-run the scan until no candidates remain.

**Gotcha:** Merging replaces the secondary record, so copy any unique annotations before confirming.
​
### Recipe 6: Filter and export a citation subgraph

Save a focused subset of the graph as a standalone collection.

1. Open the **Graph** tab on a built citation graph.
2. Select a root node and click **Select Subgraph**.
3. Set the depth and direction in the subgraph dialog.
4. Choose **Export Subgraph > Library File**.
5. Save the new library and open it to confirm the subset.

**Gotcha:** Subgraph export includes only nodes within the chosen depth, so links to outside records are dropped.

## FAQ

### How does Mango handle records with no DOI?

Records without a DOI stay usable as manual entries. They appear in the library list and can carry tags and notes, but automatic citation linking skips them until you supply a key or identifier.

### Can I keep multiple libraries open at once?

Yes. Mango opens each library in its own window, and each keeps a separate citation graph and annotation set. Changes save to the library file you opened, not to a shared store.

### What happens to my annotations when I export?

BibTeX and RIS exports carry standard fields only, so annotations and tags are not written by default. Keep the original Mango library file if you need to preserve your notes.

### How large a citation graph can Mango render?

The graph view handles libraries in the tens of thousands of records, though rendering slows as node count grows. Collapsing depth on large graphs keeps interaction responsive.

## Notes

Mango is a product of the Mango project. Windows is a trademark of Microsoft Corporation. RIS and BibTeX are format names used by their respective communities. Refer to the Mango project for current release details.

<!-- m:6f2f68f5dc -->

