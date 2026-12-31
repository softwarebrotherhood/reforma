(() => {
  const FORMAT_ROWS = [
    {
      cat: "image",
      name: "Raster Images",
      inputs: "PNG, JPG, JPEG, WebP, GIF, BMP, TIFF, ICO, QOI",
      outputs: "PNG, JPG, WebP, GIF, BMP, TIFF, ICO, QOI, PDF, ZIP",
      tier: "Tier 1 · Built-in Rust",
      isTier1: true,
    },
    {
      cat: "image",
      name: "Vector Graphics",
      inputs: "SVG",
      outputs: "PNG, JPG, WebP, ICO, PDF (50–400% scale)",
      tier: "Tier 1 · Built-in Rust",
      isTier1: true,
    },
    {
      cat: "pdf",
      name: "PDF Studio",
      inputs: "PDF, Multiple Images, Image ZIP / CBZ",
      outputs: "PNG, JPG, WebP (Hayro), TXT, MD, Merged PDF, Split PDFs",
      tier: "Tier 1 · Built-in Rust",
      isTier1: true,
    },
    {
      cat: "doc",
      name: "Markup & Text",
      inputs: "MD, HTML, TXT, DOCX",
      outputs: "PDF, HTML, MD, TXT, DOCX, EPUB",
      tier: "Tier 1 · Built-in Rust",
      isTier1: true,
    },
    {
      cat: "doc",
      name: "E-Books",
      inputs: "EPUB",
      outputs: "MD, HTML, TXT, PDF",
      tier: "Tier 1 · Built-in Rust",
      isTier1: true,
    },
    {
      cat: "media",
      name: "Subtitles",
      inputs: "SRT, VTT, ASS, SSA",
      outputs: "SRT, VTT, ASS, TXT",
      tier: "Tier 1 · Built-in Rust",
      isTier1: true,
    },
    {
      cat: "media",
      name: "Archives",
      inputs: "ZIP, CBZ, Any Files",
      outputs: "Extract Folder (Zip-Slip safe), Pack ZIP, Images → PDF",
      tier: "Tier 1 · Built-in Rust",
      isTier1: true,
    },
    {
      cat: "data",
      name: "Data & Spreadsheets",
      inputs: "CSV, JSON, YAML, TOML, XLSX, XLS, ODS",
      outputs: "CSV, JSON, YAML, TOML, XLSX",
      tier: "Tier 1 · Built-in Rust",
      isTier1: true,
    },
    {
      cat: "doc",
      name: "Rich Publishing",
      inputs: "DOCX, EPUB, RTF, ODT, RST, LaTeX",
      outputs: "MD, HTML, DOCX, EPUB, ODT, RTF, TXT",
      tier: "Tier 2 · Pandoc (auto-detected)",
      isTier1: false,
    },
    {
      cat: "doc",
      name: "Full Office Suite",
      inputs: "DOCX, DOC, XLSX, XLS, PPTX, PPT, ODT, ODS, ODP",
      outputs: "PDF, DOCX, XLSX, PPTX, ODT, ODS, ODP, PNG (2-hop)",
      tier: "Tier 2 · LibreOffice (auto-detected)",
      isTier1: false,
    },
  ];

  // 1. Theme toggle synced with system preference
  const root = document.documentElement;
  const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
  const savedTheme = localStorage.getItem("reforma-web-theme");
  const startDark = savedTheme ? savedTheme === "dark" : prefersDark;
  root.classList.toggle("dark", startDark);

  const themeBtn = document.getElementById("theme-toggle");
  if (themeBtn) {
    themeBtn.addEventListener("click", () => {
      const nextDark = !root.classList.contains("dark");
      root.classList.toggle("dark", nextDark);
      localStorage.setItem("reforma-web-theme", nextDark ? "dark" : "light");
    });
  }

  // 2. Detect visitor OS for hero button & initial mockup style
  const ua = navigator.userAgent.toLowerCase();
  const detectedOs = ua.includes("mac") ? "apple" : ua.includes("linux") ? "adwaita" : "fluent";
  const heroBtn = document.getElementById("hero-download-btn");
  if (heroBtn) {
    const label =
      detectedOs === "apple"
        ? "Download for macOS (.dmg)"
        : detectedOs === "adwaita"
          ? "Download for Linux (.AppImage / .deb)"
          : "Download for Windows (.exe / .msi)";
    heroBtn.textContent = label;
  }

  // 3. Interactive OS Preview Window Switcher
  const mockWin = document.getElementById("mock-window");
  const osSwitches = document.querySelectorAll(".os-switch");
  const applyMockOs = (os) => {
    if (mockWin) mockWin.setAttribute("data-os", os);
    osSwitches.forEach((btn) => {
      btn.classList.toggle("active", btn.getAttribute("data-target-os") === os);
    });
  };
  applyMockOs(detectedOs);
  osSwitches.forEach((btn) => {
    btn.addEventListener("click", () => {
      applyMockOs(btn.getAttribute("data-target-os") || "fluent");
    });
  });

  // 4. Interactive Mock Convert Chips
  const chips = document.querySelectorAll(".mock-chip");
  const convertBtn = document.getElementById("mock-convert-btn");
  const statusEl = document.getElementById("mock-status");
  let activeFmt = "WEBP";
  let activeNote = "Converted locally in 42 ms · 4.2 MB → 310 KB (-92%)";

  chips.forEach((chip) => {
    chip.addEventListener("click", () => {
      chips.forEach((c) => c.classList.remove("selected"));
      chip.classList.add("selected");
      activeFmt = chip.getAttribute("data-fmt") || "WEBP";
      activeNote = chip.getAttribute("data-note") || "Converted locally";
      if (convertBtn) convertBtn.textContent = `Convert to ${activeFmt}`;
      if (statusEl) statusEl.classList.remove("visible");
    });
  });

  if (convertBtn && statusEl) {
    convertBtn.addEventListener("click", () => {
      statusEl.textContent = `✓ ${activeNote}`;
      statusEl.classList.add("visible");
    });
  }

  // 5. Searchable & Filterable Format Explorer
  const tbody = document.getElementById("format-tbody");
  const tabBtns = document.querySelectorAll("#format-tabs button");
  const searchInput = document.getElementById("format-search");
  let currentCat = "all";

  const renderFormats = () => {
    if (!tbody) return;
    const q = (searchInput ? searchInput.value : "").trim().toLowerCase();
    const filtered = FORMAT_ROWS.filter((row) => {
      const catOk = currentCat === "all" || row.cat === currentCat;
      const text = `${row.name} ${row.inputs} ${row.outputs} ${row.tier}`.toLowerCase();
      return catOk && (!q || text.includes(q));
    });

    tbody.innerHTML = filtered
      .map(
        (r) => `
      <tr>
        <td><strong>${r.name}</strong></td>
        <td class="mono" style="font-size:12px">${r.inputs}</td>
        <td class="mono" style="font-size:12px">${r.outputs}</td>
        <td><span class="tag ${r.isTier1 ? "tag-tier1" : ""}">${r.tier}</span></td>
      </tr>`
      )
      .join("");
  };

  tabBtns.forEach((b) => {
    b.addEventListener("click", () => {
      tabBtns.forEach((x) => x.classList.remove("active"));
      b.classList.add("active");
      currentCat = b.getAttribute("data-cat") || "all";
      renderFormats();
    });
  });

  if (searchInput) {
    searchInput.addEventListener("input", renderFormats);
  }
  renderFormats();

  // 6. Copy CLI Snippet button
  document.querySelectorAll(".copy-code-btn").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const targetId = btn.getAttribute("data-copy");
      const el = targetId ? document.getElementById(targetId) : null;
      if (!el) return;
      try {
        await navigator.clipboard.writeText(el.textContent || "");
        const prev = btn.textContent;
        btn.textContent = "Copied!";
        setTimeout(() => {
          btn.textContent = prev;
        }, 1500);
      } catch {
        // Ignore clipboard errors
      }
    });
  });
})();
