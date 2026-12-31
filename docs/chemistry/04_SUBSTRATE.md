# CHEMISTRY MODULE 04: SUBSTRATES & INK

**Version:** 1.1.0
**Dependencies:** Mathematics Layer (Signal Processing, Constants)

## 1. Philosophy: The Forgery of the Page
In the digital age, the highest-value frauds are not always videos; they are documents. Wire transfer authorizations, passports, and medical records. Deepfakers inject new names into PDFs or prompt AI to generate photographs of forged receipts. However, the physical act of printing is a violent, messy chemical process. Ink bleeds, laser toner melts, and paper fibers scatter light. We detect document forgery by proving the pixels lack this physical chaos.

## 2. CMYK Halftone Frequency (The Rosette Test)
Commercial and office printers cannot print gray or pink. They print solid microscopic dots of Cyan, Magenta, Yellow, and Black. To create shades, they space these dots out in geometric grids called Halftone Rosettes.
* **The Forensic Law:** A scanned document must contain high-frequency spatial periodicity. If you run a line of pixels through a Fast Fourier Transform (FFT), a real print will produce massive energy spikes corresponding to the printer's DPI and the screen angle of the ink.
* **The Deepfake Detection:** If an attacker uses Photoshop to type a new bank account number onto a scanned statement, that new text is rendered digitally. It has no halftone dots. `verify_halftone_rosette()` mathematically scans the text. If the FFT returns 0 spikes, the text was injected digitally and never passed through a printhead.

## 3. Cellulose Fiber Topology
Paper is crushed wood. At a microscopic level, it is a chaotic web of cellulose fibers.
* **The Forensic Law:** "White" paper is never `#FFFFFF`. It possesses a specific mathematical noise variance caused by light bouncing off the uneven fiber topography.
* **The Deepfake Detection:** AI-hallucinated documents often feature mathematically perfect solid-color backgrounds. `verify_cellulose_substrate()` extracts the variance of the document's blank spaces. If the variance is absolute zero (`< EPSILON`), it is a digital fabrication. If the variance is too high or perfectly Gaussian, the attacker attempted to mask their forgery by layering a generic "noise" filter over the image, failing the cellulose bounds.