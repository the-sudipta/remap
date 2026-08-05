# REMAP Showcase Website

`index.html` is a self-contained static showcase built with semantic HTML, CSS, and vanilla JavaScript. It has no build step, framework, analytics, cookies, or external runtime dependency.

The GitHub Pages workflow copies the selected REMAP icon into `website/assets/remap-icon.png` during deployment. To preview locally from the repository root after the asset has been staged:

```bash
python -m http.server 8080
```

Then open `http://localhost:8080/website/`.

All displayed workbook rows are synthetic. The time-back calculator is explicitly labelled illustrative and must not be represented as measured user performance.
