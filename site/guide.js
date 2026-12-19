(() => {
  "use strict";

  const guide = document.getElementById("guide");
  const stages = [
    {
      title: "Read the window",
      detail: "Windows UI Automation tells Glide which controls are visible. Each gets a number so the model can point to the subject field by name and ID.",
      caption: "Window snapshot",
      trace: '<span>#6</span> field  "To"\n<mark>#7 field  "Subject"</mark>\n<span>#8</span> button "Send"'
    },
    {
      title: "Plan the edit",
      detail: "The model receives your request and the window description. It proposes replacing the text in field #7, then taking another look.",
      caption: "Proposed action",
      trace: '<mark>set #7</mark> "Lunch on Friday"\nlook'
    },
    {
      title: "Check the target",
      detail: "Glide checks the target itself. It stops if the field has moved, is disabled or holds a password. After clicking, it checks keyboard focus before typing.",
      caption: "Checks before typing",
      trace: 'Window     <span>unchanged</span>\nField #7   <span>editable</span>\nFocus      <mark>field #7</mark>'
    },
    {
      title: "Look again",
      detail: "Glide types the subject and reads the window again. The model can see the updated field and finish the task. The message stays in drafts.",
      caption: "Updated window",
      trace: '<span>#6</span> field  "To"\n<span>#7</span> field  "Subject"\n   =<mark>"Lunch on Friday"</mark>\n<span>#8</span> button "Send"'
    }
  ];

  const instructions = [
    ["Run the offline benchmark",
      "Compare full window descriptions with shorter change lists across seven simulated Mail screens. The benchmark uses sample data and needs no model.",
      "cargo run --release -- --bench --frames --offline"],
    ["Inspect a real window",
      "Print the controls in the foreground window locally. Switch to a test app during the three-second delay. The output can include private text.",
      "cargo run --release -- --dump-screen --delay-ms 3000"],
    ["Preview a model’s plan",
      "With Ollama running locally, replace MODEL with an installed model name. Switch to a test window during the delay. The model receives the window description and Glide prints its proposed actions.",
      'cargo run --release -- --dry-run "Describe this window" --model ollama/MODEL --delay-ms 3000'],
    ["Launch Calculator",
      "This command controls your real desktop. Glide recognizes the app name and can open it directly. Leave the mouse and keyboard idle while it runs.",
      'cargo run --release -- --run-task "Open Calculator"']
  ];

  const icon = (path) => `<svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" fill="none"
    stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">${path}</svg>`;
  const copyIcon = icon('<rect x="8" y="8" width="12" height="13" rx="2"/><path d="M15 5V4a1 1 0 0 0-1-1H5a2 2 0 0 0-2 2v10a1 1 0 0 0 1 1h1"/>');
  const arrow = icon('<path d="M4 12h16m-7-7 7 7-7 7"/>');
  const check = icon('<path d="m4 12 5 5L20 6"/>');

  guide.innerHTML = `
    <section id="how-it-works" aria-labelledby="walkthrough-heading">
      <div class="guide-inner">
        <p class="guide-label">How it works</p>
        <h2 id="walkthrough-heading">Anatomy of a command</h2>
        <div class="guide-walk">
          <div class="guide-stages" role="tablist" aria-label="Steps in an example command" aria-orientation="vertical">
            ${stages.map((stage, i) => `
              <button type="button" role="tab" id="guide-step-${i}" aria-controls="guide-explanation"
                aria-selected="${i === 0}" tabindex="${i === 0 ? 0 : -1}">
                <span aria-hidden="true">0${i + 1}</span>${stage.title}${arrow}
              </button>`).join("")}
          </div>
          <div id="guide-explanation" role="tabpanel" aria-labelledby="guide-step-0" tabindex="0">
            <div class="guide-example">
              <span class="guide-label">Example request</span>
              <p>“Set the subject to Lunch on Friday.”</p>
            </div>
            <div class="guide-frame">
              <div class="guide-trace">
                <span class="guide-label"></span>
                <pre></pre>
              </div>
              <p class="guide-detail" aria-live="polite"></p>
            </div>
            <button type="button" class="guide-next"><span>Next step</span>${arrow}</button>
          </div>
        </div>
      </div>
    </section>

    <section id="safety" aria-labelledby="safety-heading">
      <div class="guide-inner guide-split">
        <div>
          <p class="guide-label">Safety &amp; privacy</p>
          <h2 id="safety-heading">What if you ask it to send?</h2>
          <p>Glide checks the button label and dialog text. When an action needs approval, the Windows CLI declines it and stops the batch.</p>
          <div class="guide-denied"><code>click #8</code>${arrow}<strong>Send blocked</strong></div>
        </div>
        <div class="guide-questions">
          <details open>
            <summary>What does the model see?</summary>
            <p>Even a dry run sends your request and the active window’s description to your selected model. This can include titles, labels and field values. Close sensitive material first.</p>
          </details>
          <details>
            <summary>Does Glide take screenshots?</summary>
            <p>Images are off by default. With <code>--images</code>, Glide can send a JPEG of the entire monitor when Windows exposes too few controls or a live task requests another look. Other windows can be visible.</p>
          </details>
          <details>
            <summary>How does it handle passwords?</summary>
            <p>Glide skips values Windows marks as passwords. It refuses to type into password fields and inputs it cannot classify. Avoid putting secrets in your instructions.</p>
          </details>
          <details>
            <summary>How do I take over?</summary>
            <p>Move the mouse or press a key to stop further automated input. Press Escape twice within one second for the emergency stop. Actions already taken stay in effect.</p>
          </details>
        </div>
      </div>
    </section>

    <section id="get-started" aria-labelledby="start-heading">
      <div class="guide-inner guide-split">
        <div>
          <p class="guide-label">Get started</p>
          <h2 id="start-heading">Try it in PowerShell</h2>
          <p>Open PowerShell in the <code>glide-win</code> workspace on Windows. You’ll need Rust 1.86 or later and the MSVC C++ build tools. Cargo may download dependencies on the first build.</p>
        </div>
        <ol class="guide-commands">
          ${instructions.map(([title, explanation, command], i) => `
            <li>
              <h3><span aria-hidden="true">0${i+1}</span>${title}</h3>
              <p>${explanation}</p>
              <div class="guide-command">
                <code>${command}</code>
                <button type="button" aria-label="Copy command for ${title.toLowerCase()}" title="Copy command">${copyIcon}</button>
              </div>
              <span class="guide-copy-status" role="status"></span>
            </li>`).join("")}
        </ol>
      </div>
    </section>`;

  const tabs = Array.from(guide.querySelectorAll('[role="tab"]'));
  const panel = guide.querySelector("#guide-explanation");
  const next = panel.querySelector(".guide-next");
  let active = 0;

  function showStep(index) {
    active = index;
    const stage = stages[index];
    tabs.forEach((tab, i) => {
      tab.setAttribute("aria-selected", String(i === index));
      tab.tabIndex = i === index ? 0 : -1;
    });
    panel.setAttribute("aria-labelledby", tabs[index].id);
    panel.querySelector(".guide-trace .guide-label").textContent = stage.caption;
    panel.querySelector("pre").innerHTML = stage.trace;
    panel.querySelector(".guide-detail").textContent = stage.detail;
    next.querySelector("span").textContent = index === tabs.length - 1 ? "Start over" : "Next step";
  }

  tabs.forEach((tab, i) => {
    tab.addEventListener("click", () => showStep(i));
    tab.addEventListener("keydown", (event) => {
      const targets = {ArrowUp: i - 1, ArrowDown: i + 1, Home: 0, End: tabs.length - 1};
      if (!Object.hasOwn(targets, event.key)) return;
      event.preventDefault();
      showStep((targets[event.key] + tabs.length) % tabs.length);
      tabs[active].focus();
    });
  });
  next.addEventListener("click", () => {
    showStep((active + 1) % tabs.length);
  });
  showStep(0);

  guide.querySelectorAll(".guide-command").forEach((row) => {
    const button = row.querySelector("button");
    const code = row.querySelector("code");
    const status = row.nextElementSibling;
    let reset;
    button.addEventListener("click", async () => {
      clearTimeout(reset);
      try {
        await navigator.clipboard.writeText(code.textContent);
        button.innerHTML = check;
        status.textContent = "Copied to clipboard";
      } catch {
        const range = document.createRange();
        range.selectNodeContents(code);
        const selection = window.getSelection();
        selection.removeAllRanges();
        selection.addRange(range);
        status.textContent = "Command selected. Press Ctrl+C to copy.";
      }
      reset = setTimeout(() => {
        button.innerHTML = copyIcon;
        status.textContent = "";
      }, 3500);
    });
  });
})();
