/* A local, illustrative walkthrough. No desktop, network or clipboard access. */
(() => {
  const demo = document.getElementById("demo");
  if (!demo) return;
  demo.setAttribute("role", "region");
  demo.setAttribute("aria-label", "Interactive simulation of Glide in Notepad");
  demo.innerHTML = `
    <div class="gd-scene">
      <svg class="gd-landscape" viewBox="0 0 540 430" preserveAspectRatio="none" aria-hidden="true">
        <defs>
          <linearGradient id="gd-sky" x2="0" y2="1">
            <stop stop-color="#76baff"/><stop offset=".54" stop-color="#daf3ff"/>
          </linearGradient>
          <linearGradient id="gd-ridge" x1=".2" y1=".3" x2=".5" y2=".9">
            <stop stop-color="#448dfd"/><stop offset="1" stop-color="#2252f4"/>
          </linearGradient>
          <linearGradient id="gd-meadow" x1=".8" y1=".1" x2=".9" y2="1">
            <stop stop-color="#244ff5"/><stop offset="1" stop-color="#0b319f"/>
          </linearGradient>
          <pattern id="gd-stipple" width="5" height="5" patternUnits="userSpaceOnUse">
            <circle cx="1" cy="1" r=".7" fill="#c5efef"/>
          </pattern>
          <path id="gd-cloud" d="M0 28Q8 18 22 21Q26 8 43 12C48 -5 84 -7 93 16Q110 12 117 23Q133 22 138 28Z"/>
          <g id="gd-poplar">
            <path d="M-1 0V-12C-11 -15 -3 -52 0 -54C5 -52 10 -16 1 -12V0Z" fill="#174bdd"/>
            <path d="M0 -52Q-4 -35 -2 -14C-11 -21 -2 -50 0 -52" fill="#588df7"/>
          </g>
        </defs>
        <path fill="url(#gd-sky)" d="M0 0h540v430H0z"/>
        <g fill="#fffef6">
          <use href="#gd-cloud" transform="translate(-23 77) scale(1.23 1.3)"/>
          <use href="#gd-cloud" transform="translate(416 27) scale(.71 .66)"/>
          <use href="#gd-cloud" transform="translate(469 129) scale(.96 .86)"/>
          <path d="M125 40q5 -6 14 -5c6 -12 24 -12 29 0q10 -2 17 5Z" opacity=".74"/>
        </g>
        <g fill="none" stroke="#204a9c" stroke-width="1.8" stroke-linecap="round">
          <path d="M304 31q7 0 11 5q1 -6 9 -9M331 42q5 0 8 4q1 -5 7 -6M288 49q4 0 7 3q1 -4 5 -5"/>
        </g>
        <path fill="#90c5ff" d="M0 192Q100 155 227 215T540 162V430H0Z"/>
        <path fill="#73acff" d="M0 205Q100 230 240 211T540 205V430H0Z"/>
        <g>
          <use href="#gd-poplar" transform="translate(474 221) scale(.85 1.02)"/>
          <use href="#gd-poplar" transform="translate(486 218) scale(.6 .72)"/>
          <use href="#gd-poplar" transform="translate(509 222) scale(.48 .52)"/>
        </g>
        <path fill="#4b87f5" d="M0 222C183 292 352 193 540 219V430H0Z"/>
        <path fill="url(#gd-ridge)" d="M0 219Q89 213 203 248Q424 313 540 269V430H0Z"/>
        <path fill="url(#gd-stipple)" opacity=".38" d="M0 231Q89 213 203 248Q424 313 540 269V430H0Z"/>
        <path fill="url(#gd-meadow)" d="M0 332C234 318 335 300 540 227V430H0Z"/>
        <path fill="#0a339e" opacity=".4" d="M0 355C171 326 339 346 540 263V430H0Z"/>
        <path fill="#102f9b" d="M0 302Q78 295 256 331T540 374V430H0Z"/>
        <path fill="#1340cc" d="M0 291Q101 295 281 346Q80 332 0 379Z"/>
        <path fill="url(#gd-stipple)" opacity=".25" d="M0 296Q85 298 237 340Q74 338 0 379Z"/>
      </svg>
      <div class="gd-editor" aria-hidden="true">
        <div class="gd-title">
          <svg viewBox="0 0 24 24" fill="none">
            <rect x="2" y="3" width="19" height="20" rx="2" fill="#1096dd"/>
            <path d="M5 6H19V19L16 21H5Z" fill="white"/>
            <path d="M7 9H17M7 12H17M7 15H14" stroke="#409ad3" stroke-width="1.25"/>
            <path d="M6 2V5M10 2V5M14 2V5M18 2V5" stroke="#13386b" stroke-linecap="round" stroke-width="2"/>
          </svg>
          <span>Weekend.txt</span>
          <svg class="gd-window-controls" viewBox="0 0 84 12" fill="none" stroke="currentColor">
            <path d="M1 6h10M37 1.5h9v9h-9zM73 1l10 10m0-10L73 11"/>
          </svg>
        </div>
        <div class="gd-menu">File<span>Edit</span><span>View</span>
          <svg viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="1.45">
            <circle cx="9" cy="9" r="3"/><path d="M7 2.5 7.7 1h2.6l.7 1.5 1.5.6 1.7-.5 1.7 1.9-.5 1.5.6 1.5 1.4.6V10l-1.4.6-.6 1.5.5 1.6-1.7 1.8-1.7-.6-1.5.7-.7 1.4H7.7L7 15.6l-1.5-.7-1.7.6L2 13.7l.5-1.6-.5-1.5L.6 10V8.1L2 7.5 2.5 6 2 4.5l1.8-1.9 1.7.5Z"/>
          </svg>
        </div>
        <div class="gd-note">
          <span>Weekend plans</span>
          <span>- Visit the bookshop</span>
          <span>- Walk by the lake</span>
          <span class="gd-addition">- Pack a picnic</span>
        </div>
        <div class="gd-ruler"><span>Plain text</span><span>100%</span><span>UTF-8</span></div>
      </div>
      <div class="gd-pointer" aria-hidden="true">
        <svg viewBox="0 0 50 55">
          <path d="M5 4L46 26 27 31 17 51Z" stroke="white" stroke-width="4" fill="var(--coral, #ff674d)" stroke-linejoin="round"/>
        </svg>
        <span>Glide</span>
      </div>
      <button type="button" class="gd-command" aria-describedby="gd-current-step">
        <svg class="gd-wing" viewBox="0 0 44 36" fill="currentColor" aria-hidden="true">
          <path d="M1 9.5 43 1 31 12.5 1 15zM5 19l22.5-2L18 26 5 25zM8 29l7 1-6 5z"/>
        </svg>
        <span class="gd-instruction">Add “Pack a picnic” to my list</span>
        <span class="gd-action" aria-hidden="true">
          <svg viewBox="0 0 24 24">
            <path class="gd-play" d="M7 4.8q0-2 1.8-1l12 7.2q1.6 1 0 2l-12 7.2q-1.8 1-1.8-1Z" fill="currentColor"/>
            <path class="gd-next" d="M4 12H20M13 5 20 12 13 19" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linejoin="round" stroke-linecap="round"/>
            <path class="gd-replay" d="M4 4V10H10M4 10A8.2 8.2 0 1 1 5 16" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linejoin="round" stroke-linecap="round"/>
          </svg>
        </span>
      </button>
      <div class="gd-step" id="gd-current-step" role="status" aria-atomic="true"></div>
    </div>`;

  const button = demo.querySelector(".gd-command");
  const caption = demo.querySelector(".gd-step");
  const steps = [
    ["Interactive simulation · Press play to begin", "Play the demo"],
    ["Demo 1/3 · Glide finds the Notepad editor.", "Next, check keyboard focus"],
    ["Demo 2/3 · Glide checks focus before it types.", "Next, update and check the list"],
    ["Demo 3/3 · Glide checks that “Pack a picnic” appears.", "Replay the demo"],
  ];
  function show(step) {
    demo.dataset.step = String(step);
    const [description, action] = steps[step];
    button.setAttribute("aria-label", "Add “Pack a picnic” to my list. " + action + ".");
    caption.textContent = description;
  }
  button.addEventListener("click", () => {
    const current = Number(demo.dataset.step);
    show(current === steps.length - 1 ? 1 : current + 1);
  });
  window.startGlideDemo = () => {
    show(1);
    button.focus({ preventScroll: true });
  };
  show(0);
})();
