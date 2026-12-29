(function () {
  var root = document.documentElement;
  var themeToggle = document.getElementById("theme-toggle");
  var themeMeta = document.getElementById("meta-theme-color");
  var previewTabs = Array.prototype.slice.call(document.querySelectorAll(".preview-tab"));
  var previewImg = document.getElementById("preview-img");
  var copyBtn = document.getElementById("copy-cmd");
  var buildCmd = document.getElementById("build-cmd");

  function applyTheme(theme) {
    var isLight = theme === "light";
    root.setAttribute("data-theme", theme);
    root.style.colorScheme = theme;
    if (themeMeta) {
      themeMeta.setAttribute("content", isLight ? "#F7F8FA" : "#0B0D10");
    }
    if (themeToggle) {
      themeToggle.textContent = isLight ? "Dark" : "Light";
      themeToggle.setAttribute("aria-pressed", String(isLight));
    }
    try {
      localStorage.setItem("rightsidebar_theme", theme);
    } catch (e) {}
  }

  applyTheme(root.getAttribute("data-theme") === "light" ? "light" : "dark");

  if (themeToggle) {
    themeToggle.addEventListener("click", function () {
      var next = root.getAttribute("data-theme") === "light" ? "dark" : "light";
      applyTheme(next);
    });
  }

  previewTabs.forEach(function (tab) {
    tab.addEventListener("click", function () {
      previewTabs.forEach(function (t) {
        t.classList.remove("is-active");
        t.setAttribute("aria-selected", "false");
      });
      tab.classList.add("is-active");
      tab.setAttribute("aria-selected", "true");
      if (previewImg) {
        previewImg.setAttribute("src", tab.getAttribute("data-src") || "");
        previewImg.setAttribute("alt", tab.getAttribute("data-alt") || "");
      }
    });
  });

  if (copyBtn && buildCmd) {
    copyBtn.addEventListener("click", function () {
      var text = buildCmd.textContent || "";
      if (!navigator.clipboard || !navigator.clipboard.writeText) return;
      navigator.clipboard.writeText(text).then(function () {
        copyBtn.textContent = "Copied";
        setTimeout(function () {
          copyBtn.textContent = "Copy";
        }, 1600);
      });
    });
  }

  function splitWordReveal(el) {
    if (el.dataset.wordRevealReady === "true") return;
    var text = el.textContent || "";
    var parts = text.split(/(\s+)/);
    var idx = 0;
    el.textContent = "";
    el.setAttribute("aria-label", text.trim());
    parts.forEach(function (part) {
      if (!part.trim()) {
        el.appendChild(document.createTextNode(part));
        return;
      }
      var s = document.createElement("span");
      s.className = "word-reveal__word";
      s.setAttribute("aria-hidden", "true");
      s.style.setProperty("--word-index", idx++);
      s.textContent = part;
      el.appendChild(s);
    });
    el.dataset.wordRevealReady = "true";
    el.classList.add("is-ready");
  }

  var reveals = Array.prototype.slice.call(document.querySelectorAll("[data-word-reveal]"));
  var reduce = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (reduce || !("IntersectionObserver" in window)) {
    reveals.forEach(function (el) {
      el.classList.add("is-ready", "is-visible");
    });
  } else {
    var io = new IntersectionObserver(
      function (entries, obs) {
        entries.forEach(function (e) {
          if (!e.isIntersecting) return;
          e.target.classList.add("is-visible");
          obs.unobserve(e.target);
        });
      },
      { threshold: 0.15 }
    );
    reveals.forEach(function (el) {
      splitWordReveal(el);
      io.observe(el);
    });
  }
})();
