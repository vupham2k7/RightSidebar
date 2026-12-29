(function () {
  var root = document.documentElement;
  var themeToggle = document.getElementById("theme-toggle");
  var themeMeta = document.getElementById("meta-theme-color");
  var previewTabs = Array.prototype.slice.call(document.querySelectorAll(".preview-tab"));
  var previewIndicator = document.querySelector(".tab-indicator");
  var previewImg = document.getElementById("preview-img");
  var copyBtn = document.getElementById("copy-cmd");
  var copyLive = document.getElementById("copy-live");
  var buildCmd = document.getElementById("build-cmd");
  var menuToggle = document.getElementById("menu-toggle");
  var mobileNav = document.getElementById("mobile-nav");
  var modeBtns = Array.prototype.slice.call(document.querySelectorAll(".mode-btn"));
  var modeIndicator = document.querySelector(".mode-indicator");
  var deskSim = document.getElementById("desk-sim");
  var modeCaption = document.getElementById("mode-caption");
  var simState = document.getElementById("sim-state");
  var simWidthLabel = document.getElementById("sim-width-label");

  function moveIndicator(buttons, indicator, active) {
    if (!indicator || !active) return;
    indicator.style.width = active.offsetWidth + "px";
    indicator.style.transform = "translateX(" + (active.offsetLeft - buttons[0].offsetLeft) + "px)";
  }

  function applyTheme(theme) {
    var isLight = theme === "light";
    root.setAttribute("data-theme", theme);
    root.style.colorScheme = theme;
    if (themeMeta) {
      themeMeta.setAttribute("content", isLight ? "#f5f7fa" : "#0b0d10");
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
      applyTheme(root.getAttribute("data-theme") === "light" ? "dark" : "light");
    });
  }

  // Mobile menu
  if (menuToggle && mobileNav) {
    menuToggle.addEventListener("click", function () {
      var open = mobileNav.hidden;
      mobileNav.hidden = !open;
      menuToggle.setAttribute("aria-expanded", String(open));
    });
    Array.prototype.slice.call(mobileNav.querySelectorAll("a")).forEach(function (a) {
      a.addEventListener("click", function () {
        mobileNav.hidden = true;
        menuToggle.setAttribute("aria-expanded", "false");
      });
    });
    document.addEventListener("keydown", function (e) {
      if (e.key === "Escape" && !mobileNav.hidden) {
        mobileNav.hidden = true;
        menuToggle.setAttribute("aria-expanded", "false");
        menuToggle.focus();
      }
    });
  }

  // Screenshot tabs with sliding indicator + cross-fade
  function selectPreviewTab(tab) {
    previewTabs.forEach(function (t) {
      var active = t === tab;
      t.classList.toggle("is-active", active);
      t.setAttribute("aria-selected", String(active));
    });
    moveIndicator(previewTabs, previewIndicator, tab);
    if (previewImg) {
      var nextSrc = tab.getAttribute("data-src") || "";
      var nextAlt = tab.getAttribute("data-alt") || "";
      if (previewImg.getAttribute("src") !== nextSrc) {
        previewImg.classList.add("is-swapping");
        setTimeout(function () {
          previewImg.setAttribute("src", nextSrc);
          previewImg.setAttribute("alt", nextAlt);
          previewImg.classList.remove("is-swapping");
        }, 120);
      }
    }
  }

  previewTabs.forEach(function (tab, idx) {
    tab.addEventListener("click", function () {
      selectPreviewTab(tab);
    });
    tab.addEventListener("keydown", function (e) {
      if (e.key === "ArrowRight") {
        var next = previewTabs[(idx + 1) % previewTabs.length];
        next.focus();
        selectPreviewTab(next);
      } else if (e.key === "ArrowLeft") {
        var prev = previewTabs[(idx - 1 + previewTabs.length) % previewTabs.length];
        prev.focus();
        selectPreviewTab(prev);
      }
    });
  });

  // Signature moment: Pin vs Overlay AppBar simulator
  function selectMode(btn) {
    var mode = btn.getAttribute("data-mode") || "pin";
    modeBtns.forEach(function (b) {
      var active = b === btn;
      b.classList.toggle("is-active", active);
      b.setAttribute("aria-selected", String(active));
    });
    moveIndicator(modeBtns, modeIndicator, btn);
    if (deskSim) deskSim.setAttribute("data-mode", mode);
    if (mode === "pin") {
      if (modeCaption) modeCaption.textContent = "Maximized window yields right edge space via SHAppBarMessage.";
      if (simState) simState.textContent = "SHAppBarMessage · Reserved";
      if (simWidthLabel) simWidthLabel.textContent = "1520 px";
    } else {
      if (modeCaption) modeCaption.textContent = "Sidebar floats over full-width window; press Alt+S to dismiss.";
      if (simState) simState.textContent = "Overlay · Floating";
      if (simWidthLabel) simWidthLabel.textContent = "1920 px";
    }
  }

  modeBtns.forEach(function (btn) {
    btn.addEventListener("click", function () {
      selectMode(btn);
    });
  });

  // Initialize indicator positions after layout
  requestAnimationFrame(function () {
    moveIndicator(previewTabs, previewIndicator, document.querySelector(".preview-tab.is-active"));
    moveIndicator(modeBtns, modeIndicator, document.querySelector(".mode-btn.is-active"));
  });

  window.addEventListener("resize", function () {
    moveIndicator(previewTabs, previewIndicator, document.querySelector(".preview-tab.is-active"));
    moveIndicator(modeBtns, modeIndicator, document.querySelector(".mode-btn.is-active"));
  });

  // Benchmark bars animate once on scroll enter
  var compareBars = document.getElementById("compare-bars");
  var reduce = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (compareBars) {
    if (reduce || !("IntersectionObserver" in window)) {
      compareBars.classList.add("is-visible");
    } else {
      var barIo = new IntersectionObserver(
        function (entries, obs) {
          entries.forEach(function (e) {
            if (!e.isIntersecting) return;
            compareBars.classList.add("is-visible");
            obs.unobserve(e.target);
          });
        },
        { threshold: 0.25 }
      );
      barIo.observe(compareBars);
    }
  }

  // Copy build command
  if (copyBtn && buildCmd) {
    var timer = null;
    copyBtn.addEventListener("click", function () {
      var text = buildCmd.textContent || "";
      if (!navigator.clipboard || !navigator.clipboard.writeText) return;
      navigator.clipboard.writeText(text).then(function () {
        copyBtn.textContent = "Copied";
        if (copyLive) copyLive.textContent = "Copied Cargo build commands to clipboard";
        if (timer) clearTimeout(timer);
        timer = setTimeout(function () {
          copyBtn.textContent = "Copy";
        }, 1600);
      });
    });
  }

  // Word reveal
  if (!reduce) {
    Array.prototype.slice.call(document.querySelectorAll("[data-word-reveal]")).forEach(function (el) {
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
    });
  }
})();
