// Minimal JS glue for Rust/WASM Cosmic Portal Tunnel + UI interactions
const WHATSAPP_NUMBER = "916281383741";
const GITHUB_USERNAME = "swetha-g-placeholder";

const PROJECTS = [
  {
    id: "tally-prime",
    index: "01",
    title: "Tally Prime Ledger & Training",
    category: "Commerce",
    year: "2026",
    summary: "Certified practical training in digital accounting workflows, vouchers, and financial statement preparation.",
    details: "Completed structured Tally Prime certification covering company creation, ledger grouping, day-to-day accounting vouchers, trial balance verification, and foundational compliance workflows for modern commerce.",
    tags: ["Tally Prime", "Accounting", "Certification"],
  },
  {
    id: "yoga-national",
    index: "02",
    title: "National-Level Yoga Honors",
    category: "Sports",
    year: "2026",
    summary: "Second Prize at the National-Level Yoga Competition and Third Prize at District Level.",
    details: "Demonstrated precision, endurance, and mental discipline across competitive asana rounds, earning podium finishes at both district and national levels while balancing academic coursework.",
    tags: ["Yoga", "National 2nd", "District 3rd"],
  },
  {
    id: "academic-presentations",
    index: "03",
    title: "Commerce Presentations & Decks",
    category: "Design",
    year: "2026",
    summary: "Visual project presentations crafted with MS PowerPoint and Canva for seminars and workshops.",
    details: "Designed clear, structured seminar decks translating core commerce concepts into readable visual frameworks, combining communication, creativity, and time management.",
    tags: ["Canva", "MS PowerPoint", "Communication"],
  },
  {
    id: "ca-roadmap",
    index: "04",
    title: "CA Ambition & Badminton Track",
    category: "Commerce",
    year: "2026",
    summary: "Dual-track roadmap pursuing Chartered Accountancy alongside competitive badminton development.",
    details: "Long-term personal blueprint uniting professional finance ambitions with athletic discipline—continuous learning through online courses, quizzes, and regular badminton training.",
    tags: ["Chartered Accountancy", "Badminton", "Growth"],
  },
];

let warpTarget = 0;
let warpCurrent = 0;
let darkMode = true;

const rail = document.getElementById("project-rail");
function renderProjects(filter = "All") {
  const items = filter === "All" ? PROJECTS : PROJECTS.filter(p => p.category === filter);
  rail.innerHTML = items.map(p => `
    <article class="project-card" data-id="${p.id}">
      <div>
        <div class="micro-label mono">[${p.index}] — ${p.category} · ${p.year}</div>
        <h3>${p.title}</h3>
        <p class="card-body muted-text">${p.summary}</p>
      </div>
      <div class="tag-cloud">
        ${p.tags.map(t => `<span class="tag mono">${t}</span>`).join("")}
      </div>
    </article>
  `).join("");

  rail.querySelectorAll(".project-card").forEach(card => {
    card.addEventListener("click", () => openCaseStudy(card.dataset.id));
  });
}
renderProjects();

document.querySelectorAll(".pill-tab").forEach(btn => {
  btn.addEventListener("click", () => {
    document.querySelectorAll(".pill-tab").forEach(b => b.classList.remove("active"));
    btn.classList.add("active");
    renderProjects(btn.dataset.filter);
  });
});

document.getElementById("rail-prev").addEventListener("click", () => {
  rail.scrollBy({ left: -380, behavior: "smooth" });
});
document.getElementById("rail-next").addEventListener("click", () => {
  rail.scrollBy({ left: 380, behavior: "smooth" });
});

const caseModal = document.getElementById("case-modal");
function openCaseStudy(id) {
  const p = PROJECTS.find(x => x.id === id);
  if (!p) return;
  warpTarget = 1.0;
  setTimeout(() => { warpTarget = 0.0; }, 600);

  document.getElementById("modal-meta").textContent = `[${p.index}] — ${p.category} · ${p.year}`;
  document.getElementById("modal-title").textContent = p.title;
  document.getElementById("modal-desc").textContent = p.details;
  document.getElementById("modal-tags").innerHTML = p.tags.map(t => `<span class="tag mono">${t}</span>`).join("");
  caseModal.hidden = false;
}
document.getElementById("close-case-modal").addEventListener("click", () => {
  warpTarget = 0.6;
  setTimeout(() => { warpTarget = 0.0; }, 450);
  caseModal.hidden = true;
});

const themeBtn = document.getElementById("theme-toggle");
themeBtn.addEventListener("click", () => {
  darkMode = !darkMode;
  document.documentElement.setAttribute("data-theme", darkMode ? "dark" : "light");
  themeBtn.textContent = darkMode ? "LIGHT" : "DARK";
});

const portrait = document.getElementById("portrait-portal");
let lastScrollY = window.scrollY;
window.addEventListener("scroll", () => {
  const y = window.scrollY;
  const vel = Math.min(Math.abs(y - lastScrollY) / 40, 1.0);
  lastScrollY = y;
  warpTarget = Math.max(warpTarget, vel * 0.85);
  setTimeout(() => { warpTarget *= 0.85; }, 120);

  const scale = 1 + Math.min(y / 1400, 0.14);
  if (portrait) portrait.style.transform = `scale(${scale.toFixed(3)})`;
}, { passive: true });

const waModal = document.getElementById("wa-modal");
document.getElementById("open-wa-modal").addEventListener("click", () => {
  waModal.hidden = false;
});
document.getElementById("close-wa-modal").addEventListener("click", () => {
  waModal.hidden = true;
});
document.getElementById("send-wa-btn").addEventListener("click", () => {
  const note = document.getElementById("wa-note").value.trim()
    || "Hi Swetha, I saw your portfolio and would like to connect.";
  const url = `https://wa.me/${WHATSAPP_NUMBER}?text=${encodeURIComponent(note)}`;
  window.open(url, "_blank", "noopener");
  waModal.hidden = true;
});

fetch(`https://api.github.com/users/${GITHUB_USERNAME}`)
  .then(r => r.ok ? r.json() : null)
  .then(data => {
    const badge = document.getElementById("gh-badge");
    if (badge && data && typeof data.public_repos === "number") {
      badge.textContent = `[repos: ${data.public_repos}]`;
    }
  })
  .catch(() => {
    const badge = document.getElementById("gh-badge");
    if (badge) badge.textContent = "[repos: 0]";
  });

async function bootWasmPortal() {
  const canvas = document.getElementById("portal-canvas");
  if (!canvas || window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;

  try {
    const wasm = await import("./pkg/swetha_cosmic_portfolio.js");
    await wasm.default();
    const portal = new wasm.CosmicPortal(canvas);

    function resize() {
      canvas.width = window.innerWidth;
      canvas.height = window.innerHeight;
    }
    window.addEventListener("resize", resize);
    resize();

    const start = performance.now();
    function frame(now) {
      warpCurrent += (warpTarget - warpCurrent) * 0.08;
      portal.render((now - start) * 0.001, canvas.width, canvas.height, warpCurrent, darkMode);
      requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
  } catch (err) {
    console.info("WASM portal not yet built; running static editorial canvas.");
  }
}
bootWasmPortal();
