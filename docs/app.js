(function () {
  const root = document.documentElement;
  const themeBtn = document.getElementById("theme-toggle");
  const saved = localStorage.getItem("rs-theme");
  if (saved === "light" || saved === "dark") {
    root.dataset.theme = saved;
  }

  themeBtn?.addEventListener("click", () => {
    const next = root.dataset.theme === "light" ? "dark" : "light";
    root.dataset.theme = next;
    localStorage.setItem("rs-theme", next);
  });

  const tabs = document.querySelectorAll(".preview-tab");
  const img = document.getElementById("preview-img");
  tabs.forEach((tab) => {
    tab.addEventListener("click", () => {
      tabs.forEach((t) => t.setAttribute("aria-selected", "false"));
      tab.setAttribute("aria-selected", "true");
      if (img && tab.dataset.src) {
        img.src = tab.dataset.src;
        img.alt = tab.dataset.alt || "RightSidebar screenshot";
      }
    });
  });

  const copyBtn = document.getElementById("copy-cmd");
  const cmdEl = document.getElementById("build-cmd");
  copyBtn?.addEventListener("click", async () => {
    if (!cmdEl) return;
    try {
      await navigator.clipboard.writeText(cmdEl.textContent || "");
      copyBtn.textContent = "Copied";
      setTimeout(() => {
        copyBtn.textContent = "Copy";
      }, 1500);
    } catch {
      copyBtn.textContent = "Failed";
      setTimeout(() => {
        copyBtn.textContent = "Copy";
      }, 1500);
    }
  });
})();
