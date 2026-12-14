// Dashboard behaviour: the Markdown editor, image upload into posts, cover preview,
// copy-to-clipboard, and a guard against losing unsaved edits.
(function () {
  "use strict";

  // Text-label toolbar: the default icons come from a CDN, and the dashboard must work offline.
  function toolbar(insertImage) {
    const b = (name, text, title) => ({ name, text, title, className: "tb-" + name, action: EasyMDE[name] });
    return [
      b("toggleBold", "B", "Bold"), b("toggleItalic", "I", "Italic"), b("toggleHeadingSmaller", "H", "Heading"),
      "|", b("toggleUnorderedList", "• List", "Bulleted list"), b("toggleOrderedList", "1. List", "Numbered list"),
      b("toggleBlockquote", "❝", "Quote"), b("toggleCodeBlock", "</>", "Code block"), b("drawLink", "Link", "Link"),
      { name: "upload-image", text: "🖼 Image", title: "Upload an image and insert it", className: "tb-image", action: insertImage },
      "|", b("togglePreview", "Preview", "Preview"), b("toggleSideBySide", "Side by side", "Side-by-side preview"),
    ];
  }

  async function uploadImage(file) {
    const alt = window.prompt("Alt text (describe the image):", "") || "";
    const body = new FormData();
    body.append("file", file);
    body.append("alt", alt);
    const res = await fetch("/admin/uploads", { method: "POST", body, headers: { Accept: "application/json" } });
    const data = await res.json().catch(() => ({}));
    if (!res.ok) throw new Error(data.error || "Upload failed (" + res.status + ")");
    return data;
  }

  function addCoverOption(upload) {
    const select = document.querySelector('select[name="cover"]');
    if (!select) return;
    const opt = new Option(upload.filename + (upload.alt ? " (" + upload.alt + ")" : ""), upload.pid);
    opt.dataset.url = upload.url;
    select.add(opt, 1);
  }

  function initEditor(textarea) {
    if (textarea.dataset.ready) return;
    textarea.dataset.ready = "1";
    const form = textarea.form;
    let mde;
    const insertImage = () => {
      const input = Object.assign(document.createElement("input"), { type: "file", accept: "image/*" });
      input.onchange = async () => {
        if (!input.files[0]) return;
        try {
          const up = await uploadImage(input.files[0]);
          mde.codemirror.replaceSelection("![" + (up.alt || "") + "](" + up.url + ")");
          addCoverOption(up);
        } catch (e) {
          window.alert(e.message);
        }
      };
      input.click();
    };
    mde = new EasyMDE({
      element: textarea,
      autoDownloadFontAwesome: false,
      spellChecker: false,
      status: ["lines", "words"],
      forceSync: true, // keep the <textarea> current so the form posts the latest text
      toolbar: toolbar(insertImage),
    });
    mde.codemirror.on("change", () => form && (form.dataset.dirty = "1"));
  }

  function initCoverPreview(root) {
    root.querySelectorAll('select[name="cover"]').forEach((select) => {
      const img = select.closest("form").querySelector(".cover-preview");
      const show = () => {
        const url = select.selectedOptions[0] && select.selectedOptions[0].dataset.url;
        img.hidden = !url;
        if (url) img.src = url;
      };
      select.addEventListener("change", show);
      show();
    });
  }

  function initDirtyGuard(root) {
    root.querySelectorAll("form[data-dirty-guard]").forEach((form) => {
      form.addEventListener("input", () => (form.dataset.dirty = "1"));
      form.addEventListener("submit", () => delete form.dataset.dirty);
    });
  }

  const dirtyForm = () => document.querySelector("form[data-dirty-guard][data-dirty]");

  // Publish/unpublish/delete act on the saved post, so unsaved edits would be lost
  document.addEventListener("submit", (e) => {
    if (e.target.matches("form[data-needs-saved]") && dirtyForm()
        && !window.confirm("You have unsaved changes. Continue without saving them?")) {
      e.preventDefault();
      e.stopImmediatePropagation();
    }
  }, true);
  document.addEventListener("htmx:beforeRequest", (e) => {
    const el = e.detail.elt;
    // Links only: forms that act on the post are handled by the submit guard above
    if (el.tagName === "A" && dirtyForm()
        && !window.confirm("You have unsaved changes. Leave without saving?")) {
      e.preventDefault();
    }
  });
  window.addEventListener("beforeunload", (e) => { if (dirtyForm()) e.preventDefault(); });

  document.addEventListener("click", (e) => {
    const code = e.target.closest(".copyable");
    if (code && navigator.clipboard) {
      navigator.clipboard.writeText(code.textContent.trim());
      code.title = "Copied!";
    }
  });

  function init(root) {
    root.querySelectorAll("textarea[data-markdown]").forEach(initEditor);
    initCoverPreview(root);
    initDirtyGuard(root);
  }
  document.addEventListener("DOMContentLoaded", () => {
    init(document);
    // hx-boost swaps the page body; set up whatever arrived
    document.body.addEventListener("htmx:load", (e) => init(e.detail.elt));
  });
})();
