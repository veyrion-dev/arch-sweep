"use strict";
const invoke = window.__TAURI__.core.invoke;

const I18N = {
  ar: {
    brand_sub: "منظّف آرش",
    nav_dashboard: "لوحة القيادة", nav_clean: "التنظيف", nav_programs: "البرامج",
    nav_files: "ملفات كبيرة ومكررة", nav_about: "حول والإعدادات",
    dash_title: "لوحة القيادة", rescan: "إعادة الفحص", scanning: "جارٍ فحص الجهاز…",
    disk_used_label: "من القرص مستخدم", used: "المستخدم", free: "الحر", total: "الإجمالي",
    cleanable: "قابل للتنظيف الآن", review_clean: "مراجعة التنظيف ←",
    programs_count: "برنامج مثبت صراحة", likely_unused: "يبدو غير مستخدم",
    review_programs: "مراجعة البرامج ←", memory: "الذاكرة المتاحة", system: "النظام",
    clean_title: "التنظيف الآمن",
    clean_sub: "كل فئة تُعاين أولًا، ولا يُحذف شيء دون تأكيدك. عمليات النظام تطلب كلمة المرور من النظام نفسه.",
    programs_title: "البرامج المثبتة",
    programs_sub: "حزم مثبّتة صراحة عبر pacman وAUR وFlatpak.",
    usage_disclaimer: "تصنيف «غير مستخدم» تقدير مبني على إشارات مثل آخر وصول للملف التنفيذي وقائمة الملفات الحديثة وعمر التثبيت — وليس يقينًا. راجع السبب المكتوب تحت كل برنامج قبل إلغاء تثبيته.",
    search_programs: "ابحث عن برنامج…", filter_all: "الكل", filter_unused: "يبدو غير مستخدم",
    sort_size: "الفرز: الحجم", sort_last_used: "الفرز: آخر استخدام",
    sort_name: "الفرز: الاسم", sort_install: "الفرز: تاريخ التثبيت",
    no_programs: "لا توجد برامج مطابقة.",
    files_title: "ملفات كبيرة ومكررة",
    files_sub: "فحص مجلد المنزل (دون الكاش والسلة). المكررات تُطابَق بالحجم ثم بصمة جزئية ثم بصمة كاملة. النقل إلى السلة فقط، لا حذف نهائي.",
    start_scan: "ابدأ الفحص",
    scanning_files: "جارٍ فحص الملفات وحساب البصمات… قد يستغرق وقتًا حسب الحجم.",
    duplicates: "المجموعات المكررة", trash_selected: "نقل المحدد إلى السلة",
    no_duplicates: "لا توجد ملفات مكررة أكبر من 1 ميجا.", largest_files: "أكبر الملفات",
    about_title: "حول والإعدادات",
    about_desc: "منظّف ملفات ومدير برامج مخصص لـ Arch Linux وما بُني عليه مثل CachyOS. مكتوب بـ Rust، ويعمل محليًا بالكامل دون أي اتصال بالشبكة.",
    safety_title: "قواعد الأمان",
    safety_1: "لا حذف تلقائي أبدًا؛ كل عملية تبدأ بمعاينة وتأكيد صريح.",
    safety_2: "حذف ملفات المستخدم مقيد بجذور مسموحة (~/.cache والسلة) بعد التحقق من المسار الحقيقي.",
    safety_3: "عمليات النظام عبر pkexec، فيظهر طلب كلمة المرور من النظام نفسه.",
    safety_4: "إلغاء التثبيت بـ pacman -Rns دون حذف متسلسل، وحزم النظام الحرجة محمية من الإزالة.",
    safety_5: "الملفات المكررة تُنقل إلى سلة المهملات ولا تُحذف نهائيًا.",
    safety_6: "كل عملية تُسجَّل في ~/.local/share/arch-sweep/operations.log",
    settings_title: "الإعدادات", language: "اللغة",
    cancel: "إلغاء", confirm: "تأكيد",
    not_arch: "تنبيه: هذا الجهاز لا يبدو Arch أو CachyOS (أو pacman غير موجود). فئات التنظيف الخاصة بـ pacman وإلغاء التثبيت لن تعمل هنا، لكن فحص الكاش والملفات يعمل.",
    of_total: "من", programs_size_note: "حجمها الإجمالي", mem_of: "من أصل",
    distro: "التوزيعة", kernel: "النواة", hostname: "اسم الجهاز", home: "مجلد المنزل",
    home_disk: "قرص المنزل", pacman: "pacman", flatpak: "Flatpak",
    available: "متاح", not_available: "غير متاح",
    files_word: "ملف", clean_now: "نظّف هذه الفئة", nothing: "لا شيء للتنظيف",
    needs_password: "يطلب كلمة المرور", caution: "راجع قبل الحذف",
    confirm_clean_title: "تأكيد التنظيف",
    confirm_clean_body: "سيتم تنظيف «{title}» وتحرير نحو {size}. لا يمكن التراجع عن حذف الكاش والسجلات.",
    confirm_clean_cmd: "الأمر الذي سيُنفذ:",
    working: "جارٍ التنفيذ…",
    uninstall: "إلغاء التثبيت", protected: "محمي",
    usage_unused: "يبدو غير مستخدم", usage_rare: "نادر الاستخدام",
    usage_active: "نشط", usage_unknown: "غير مؤكد",
    last_used: "آخر استخدام تقديري", installed: "ثُبّت", never: "غير معروف",
    programs_shown: "عرض {n} من {total} برنامجًا — مجموع أحجام المعروض {size}",
    confirm_uninstall_title: "إلغاء تثبيت {name}؟",
    will_free: "المساحة التي ستتحرر تقريبًا: {size}",
    required_by: "برامج تعتمد عليه:", also_removed: "سيُزال معه أيضًا (تبعيات لم تعد مطلوبة):",
    command_will_run: "الأمر الذي سيُنفذ:",
    password_note: "سيطلب النظام كلمة المرور عبر pkexec.",
    reason_running_now: "يعمل الآن",
    reason_in_recently_used: "ظهر في قائمة الملفات/البرامج الحديثة",
    reason_exec_atime: "حسب آخر وصول لملفه التنفيذي",
    reason_used_last_2_weeks: "استُخدم خلال آخر أسبوعين",
    reason_used_last_2_months: "آخر استخدام خلال آخر شهرين",
    reason_not_used_2_6_months: "لم يُستخدم منذ 2–6 أشهر",
    reason_not_used_over_6_months: "لم يُستخدم منذ أكثر من 6 أشهر",
    reason_no_usage_trace: "لا أثر استخدام معروف",
    reason_installed_long_ago: "مثبت منذ أكثر من 6 أشهر",
    reason_installed_months_ago: "مثبت منذ أشهر",
    reason_recently_installed: "مثبت حديثًا، الحكم مبكر",
    dup_copies: "{n} نسخ × {size}", dup_wasted: "مهدر {size}",
    keep_one: "النسخة المحفوظة افتراضيًا",
    files_summary: "فُحص {files} ملفًا ({size}){truncated} — المكررات تهدر {wasted}",
    truncated_note: " (توقف عند الحد الأقصى)",
    confirm_trash_title: "نقل إلى سلة المهملات؟",
    confirm_trash_body: "سيُنقل {n} ملفًا ({size}) إلى سلة المهملات، ويمكنك استرجاعها من مدير الملفات.",
    selected_count: "نقل المحدد إلى السلة ({n})",
    error_prefix: "حدث خطأ: ",
  },
  en: {
    brand_sub: "Arch Cleaner",
    nav_dashboard: "Dashboard", nav_clean: "Clean", nav_programs: "Programs",
    nav_files: "Large & duplicate files", nav_about: "About & settings",
    dash_title: "Dashboard", rescan: "Rescan", scanning: "Scanning your system…",
    disk_used_label: "of disk used", used: "Used", free: "Free", total: "Total",
    cleanable: "Cleanable now", review_clean: "Review cleaning →",
    programs_count: "Explicitly installed programs", likely_unused: "Likely unused",
    review_programs: "Review programs →", memory: "Available memory", system: "System",
    clean_title: "Safe cleaning",
    clean_sub: "Every category is previewed first; nothing is deleted without your confirmation. System actions ask for your password through the system itself.",
    programs_title: "Installed programs",
    programs_sub: "Explicitly installed pacman, AUR and Flatpak packages.",
    usage_disclaimer: "“Unused” is an estimate from signals such as executable access time, the recently-used list and install age — not a certainty. Read the reason under each program before uninstalling.",
    search_programs: "Search programs…", filter_all: "All", filter_unused: "Likely unused",
    sort_size: "Sort: size", sort_last_used: "Sort: last used",
    sort_name: "Sort: name", sort_install: "Sort: install date",
    no_programs: "No matching programs.",
    files_title: "Large & duplicate files",
    files_sub: "Scans your home folder (excluding cache and trash). Duplicates match by size, then partial hash, then full SHA-256. Files go to trash only, never permanent deletion.",
    start_scan: "Start scan",
    scanning_files: "Scanning files and hashing… this can take a while.",
    duplicates: "Duplicate groups", trash_selected: "Move selected to trash",
    no_duplicates: "No duplicates larger than 1 MiB.", largest_files: "Largest files",
    about_title: "About & settings",
    about_desc: "A file cleaner and program manager built for Arch Linux and derivatives such as CachyOS. Written in Rust; runs fully locally with no network access.",
    safety_title: "Safety rules",
    safety_1: "Never deletes automatically; every action starts with a preview and explicit confirmation.",
    safety_2: "User-file deletion is restricted to allowed roots (~/.cache and trash) after canonical path checks.",
    safety_3: "System actions run through pkexec, so the password prompt comes from the system itself.",
    safety_4: "Uninstall uses pacman -Rns with no cascade; critical system packages are protected.",
    safety_5: "Duplicate files are moved to trash, never permanently deleted.",
    safety_6: "Every operation is logged to ~/.local/share/arch-sweep/operations.log",
    settings_title: "Settings", language: "Language",
    cancel: "Cancel", confirm: "Confirm",
    not_arch: "Note: this machine does not look like Arch/CachyOS (or pacman is missing). pacman cleaning and uninstall will not work here, but cache and file scanning do.",
    of_total: "of", programs_size_note: "total size", mem_of: "of",
    distro: "Distribution", kernel: "Kernel", hostname: "Hostname", home: "Home folder",
    home_disk: "Home disk", pacman: "pacman", flatpak: "Flatpak",
    available: "available", not_available: "not available",
    files_word: "files", clean_now: "Clean this category", nothing: "Nothing to clean",
    needs_password: "asks for password", caution: "review before deleting",
    confirm_clean_title: "Confirm cleaning",
    confirm_clean_body: "“{title}” will be cleaned, freeing about {size}. Cache/log deletion cannot be undone.",
    confirm_clean_cmd: "Command that will run:",
    working: "Working…",
    uninstall: "Uninstall", protected: "Protected",
    usage_unused: "Likely unused", usage_rare: "Rarely used",
    usage_active: "Active", usage_unknown: "Uncertain",
    last_used: "Est. last used", installed: "Installed", never: "unknown",
    programs_shown: "Showing {n} of {total} programs — shown total {size}",
    confirm_uninstall_title: "Uninstall {name}?",
    will_free: "Space freed (approx.): {size}",
    required_by: "Required by:", also_removed: "Also removed (no longer needed):",
    command_will_run: "Command that will run:",
    password_note: "The system will ask for your password via pkexec.",
    reason_running_now: "running now",
    reason_in_recently_used: "appears in recently-used",
    reason_exec_atime: "from executable access time",
    reason_used_last_2_weeks: "used in the last 2 weeks",
    reason_used_last_2_months: "last used within 2 months",
    reason_not_used_2_6_months: "not used for 2–6 months",
    reason_not_used_over_6_months: "not used for over 6 months",
    reason_no_usage_trace: "no known usage trace",
    reason_installed_long_ago: "installed over 6 months ago",
    reason_installed_months_ago: "installed months ago",
    reason_recently_installed: "recently installed, too early to judge",
    dup_copies: "{n} copies × {size}", dup_wasted: "wasted {size}",
    keep_one: "kept by default",
    files_summary: "Scanned {files} files ({size}){truncated} — duplicates waste {wasted}",
    truncated_note: " (stopped at the file cap)",
    confirm_trash_title: "Move to trash?",
    confirm_trash_body: "{n} file(s) ({size}) will be moved to trash; you can restore them from your file manager.",
    selected_count: "Move selected to trash ({n})",
    error_prefix: "Error: ",
  },
};

let lang = "ar";
const t = (key, vars) => {
  let s = (I18N[lang] && I18N[lang][key]) || I18N.ar[key] || key;
  if (vars) for (const [k, v] of Object.entries(vars)) s = s.replace("{" + k + "}", v);
  return s;
};

function fmtSize(bytes) {
  if (!bytes) return "\u20660 B\u2069";
  const units = ["B", "KiB", "MiB", "GiB", "TiB"];
  let i = 0, v = bytes;
  while (v >= 1024 && i < units.length - 1) { v /= 1024; i++; }
  return "\u2066" + (i === 0 ? v : v.toFixed(v >= 100 ? 0 : 1)) + " " + units[i] + "\u2069";
}
function fmtDate(epoch) {
  if (!epoch) return t("never");
  const d = new Date(epoch * 1000);
  return d.toLocaleDateString(lang === "ar" ? "ar-EG" : "en-GB", {
    year: "numeric", month: "short", day: "numeric",
  });
}
const $ = (sel) => document.querySelector(sel);
const el = (tag, cls, text) => {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text !== undefined) e.textContent = text;
  return e;
};

let toastTimer = null;
function toast(message, isError) {
  const box = $("#toast");
  box.textContent = message;
  box.className = isError ? "error" : "";
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => box.classList.add("hidden"), 5200);
}

let modalResolve = null;
function confirmModal(title, bodyNodes, confirmLabel) {
  $("#modal-title").textContent = title;
  const body = $("#modal-body");
  body.innerHTML = "";
  for (const n of bodyNodes) body.appendChild(n);
  $("#modal-confirm").textContent = confirmLabel || t("confirm");
  $("#modal-backdrop").classList.remove("hidden");
  return new Promise((resolve) => { modalResolve = resolve; });
}
function closeModal(value) {
  $("#modal-backdrop").classList.add("hidden");
  if (modalResolve) { modalResolve(value); modalResolve = null; }
}
$("#modal-cancel").addEventListener("click", () => closeModal(false));
$("#modal-confirm").addEventListener("click", () => closeModal(true));
$("#modal-backdrop").addEventListener("click", (e) => {
  if (e.target.id === "modal-backdrop") closeModal(false);
});

/* ---------------- navigation ---------------- */
let currentPage = "dashboard";
const loaded = { dashboard: false, clean: false, programs: false, files: false };
function goto(page) {
  currentPage = page;
  document.querySelectorAll(".nav-item").forEach((b) =>
    b.classList.toggle("active", b.dataset.page === page));
  document.querySelectorAll(".page").forEach((s) =>
    s.classList.toggle("active", s.id === "page-" + page));
  if (page === "dashboard" && !loaded.dashboard) loadDashboard();
  if (page === "clean" && !loaded.clean) loadClean();
  if (page === "programs" && !loaded.programs) loadPrograms();
}
document.querySelectorAll(".nav-item").forEach((b) =>
  b.addEventListener("click", () => goto(b.dataset.page)));
document.querySelectorAll("[data-goto]").forEach((b) =>
  b.addEventListener("click", () => goto(b.dataset.goto)));

/* ---------------- dashboard ---------------- */
let dashboardData = null;
async function loadDashboard() {
  $("#dash-loading").classList.remove("hidden");
  $("#dash-content").classList.add("hidden");
  try {
    dashboardData = await invoke("get_dashboard");
    loaded.dashboard = true;
    renderDashboard();
  } catch (e) {
    toast(t("error_prefix") + e, true);
  } finally {
    $("#dash-loading").classList.add("hidden");
    $("#dash-content").classList.remove("hidden");
  }
}
function renderDashboard() {
  const d = dashboardData;
  if (!d) return;
  $("#dash-subtitle").textContent = d.distro + " · " + d.hostname;
  const warn = $("#arch-warning");
  if (!d.is_arch_based || !d.pacman_available) {
    warn.textContent = t("not_arch");
    warn.classList.remove("hidden");
  } else {
    warn.classList.add("hidden");
  }
  const pct = d.disk_total ? Math.round((d.disk_used / d.disk_total) * 100) : 0;
  $("#disk-pct").textContent = pct + "%";
  const r = 68, c = 2 * Math.PI * r;
  $("#disk-donut").innerHTML =
    '<circle cx="80" cy="80" r="' + r + '" fill="none" stroke="#1d3942" stroke-width="15"/>' +
    '<circle cx="80" cy="80" r="' + r + '" fill="none" stroke="#2dd4bf" stroke-width="15" ' +
    'stroke-linecap="round" stroke-dasharray="' + (c * pct / 100) + " " + c + '"/>';
  $("#disk-used").textContent = fmtSize(d.disk_used);
  $("#disk-free").textContent = fmtSize(d.disk_free);
  $("#disk-total").textContent = fmtSize(d.disk_total);
  $("#stat-cleanable").textContent = fmtSize(d.cleanable_bytes);
  $("#stat-programs").textContent = d.packages_count;
  $("#stat-programs-size").textContent = t("programs_size_note") + " " + fmtSize(d.packages_bytes);
  $("#stat-unused").textContent = d.likely_unused_count;
  $("#stat-mem").textContent = fmtSize(d.mem_available);
  $("#stat-mem-total").textContent = t("mem_of") + " " + fmtSize(d.mem_total);

  const badgeClean = $("#badge-clean");
  badgeClean.textContent = fmtSize(d.cleanable_bytes);
  badgeClean.classList.toggle("show", d.cleanable_bytes > 0);
  const badgeUnused = $("#badge-unused");
  badgeUnused.textContent = d.likely_unused_count;
  badgeUnused.classList.toggle("show", d.likely_unused_count > 0);

  const kv = $("#system-kv");
  kv.innerHTML = "";
  const rows = [
    [t("distro"), d.distro],
    [t("kernel"), d.kernel],
    [t("hostname"), d.hostname],
    [t("home"), d.home],
    [t("home_disk"), fmtSize(d.home_used) + " / " + fmtSize(d.home_total)],
    [t("pacman"), d.pacman_available ? t("available") : t("not_available")],
    [t("flatpak"), d.flatpak_available ? t("available") : t("not_available")],
  ];
  for (const [k, v] of rows) {
    const div = el("div", "kv");
    div.appendChild(el("span", null, k));
    div.appendChild(el("b", null, v));
    kv.appendChild(div);
  }
}
$("#dash-rescan").addEventListener("click", () => {
  loaded.clean = false; loaded.programs = false; loadDashboard();
});

/* ---------------- clean ---------------- */
let cleanCats = [];
async function loadClean() {
  $("#clean-loading").classList.remove("hidden");
  try {
    cleanCats = await invoke("scan_clean");
    loaded.clean = true;
    renderClean();
  } catch (e) {
    toast(t("error_prefix") + e, true);
  } finally {
    $("#clean-loading").classList.add("hidden");
  }
}
function renderClean() {
  const list = $("#clean-list");
  list.innerHTML = "";
  for (const cat of cleanCats) {
    const card = el("div", "card clean-cat");
    const head = el("div", "clean-head");
    const titleBox = el("div");
    const titleRow = el("div", "clean-title");
    titleRow.appendChild(document.createTextNode(lang === "ar" ? cat.title_ar : cat.title_en));
    if (cat.action === "pkexec") {
      const tag = el("span", "tag pkexec", t("needs_password"));
      tag.style.marginInlineStart = "8px";
      titleRow.appendChild(tag);
    }
    if (cat.caution) {
      const tag = el("span", "tag caution", t("caution"));
      tag.style.marginInlineStart = "8px";
      titleRow.appendChild(tag);
    }
    titleBox.appendChild(titleRow);
    titleBox.appendChild(el("div", "clean-desc", lang === "ar" ? cat.desc_ar : cat.desc_en));
    head.appendChild(titleBox);
    const sizeBox = el("div", "clean-size");
    sizeBox.appendChild(el("b", null, fmtSize(cat.bytes)));
    sizeBox.appendChild(el("span", null, cat.files + " " + t("files_word")));
    head.appendChild(sizeBox);
    head.addEventListener("click", () => card.classList.toggle("open"));
    card.appendChild(head);

    const body = el("div", "clean-body");
    const selectable = cat.id === "user-cache" || cat.id === "aur-cache" || cat.id === "orphans";
    for (const item of cat.items) {
      const row = el("div", "clean-item");
      if (selectable) {
        const cb = document.createElement("input");
        cb.type = "checkbox";
        cb.className = "clean-check item-check";
        cb.dataset.itemId = item.id;
        cb.checked = cat.id !== "user-cache" && cat.id !== "orphans";
        cb.addEventListener("change", () => updateCleanButton(cat, card));
        row.appendChild(cb);
      }
      const labelBox = el("div");
      labelBox.appendChild(el("div", null, item.label));
      if (item.path) labelBox.appendChild(el("div", "path", item.path));
      row.appendChild(labelBox);
      row.appendChild(el("b", null, fmtSize(item.bytes)));
      body.appendChild(row);
    }
    if (cat.items.length === 0) {
      body.appendChild(el("div", "muted", t("nothing")));
    }
    const actions = el("div", "clean-actions");
    if (cat.action === "unavailable") {
      actions.appendChild(el("span", "unavailable-note",
        lang === "ar" ? cat.unavailable_reason_ar : cat.unavailable_reason_en));
    } else {
      const btn = el("button", "danger-btn clean-btn", t("clean_now"));
      btn.disabled = cat.bytes === 0 && cat.id !== "orphans";
      btn.addEventListener("click", () => runClean(cat, card, btn));
      actions.appendChild(btn);
      if (cat.command_preview) {
        actions.appendChild(el("span", "cmd-preview", cat.command_preview));
      }
    }
    body.appendChild(actions);
    card.appendChild(body);
    list.appendChild(card);
    updateCleanButton(cat, card);
  }
}
function selectedItems(card) {
  return Array.from(card.querySelectorAll(".item-check:checked")).map((c) => c.dataset.itemId);
}
function updateCleanButton(cat, card) {
  const btn = card.querySelector(".clean-btn");
  if (!btn) return;
  const selectable = cat.id === "user-cache" || cat.id === "aur-cache" || cat.id === "orphans";
  if (selectable) {
    const chosen = selectedItems(card);
    const bytes = cat.items.filter((i) => chosen.includes(i.id)).reduce((s, i) => s + i.bytes, 0);
    btn.disabled = chosen.length === 0;
    btn.textContent = t("clean_now") + " (" + fmtSize(bytes) + ")";
  }
}
async function runClean(cat, card, btn) {
  const chosen = selectedItems(card);
  const title = lang === "ar" ? cat.title_ar : cat.title_en;
  const bytes = (cat.id === "user-cache" || cat.id === "aur-cache" || cat.id === "orphans")
    ? cat.items.filter((i) => chosen.includes(i.id)).reduce((s, i) => s + i.bytes, 0)
    : cat.bytes;
  const nodes = [el("p", null, t("confirm_clean_body", { title, size: fmtSize(bytes) }))];
  if (cat.command_preview) {
    nodes.push(el("p", "muted", t("confirm_clean_cmd")));
    nodes.push(el("div", "cmd-preview", cat.command_preview));
  }
  if (cat.id === "orphans") {
    const ul = el("ul");
    for (const i of cat.items.filter((i) => chosen.includes(i.id))) {
      ul.appendChild(el("li", null, i.label + " — " + fmtSize(i.bytes)));
    }
    nodes.push(ul);
  }
  const ok = await confirmModal(t("confirm_clean_title"), nodes, t("clean_now"));
  if (!ok) return;
  btn.disabled = true;
  btn.textContent = t("working");
  try {
    const res = await invoke("execute_clean", {
      categoryId: cat.id,
      selectedItemIds: chosen,
    });
    toast(lang === "ar" ? res.message_ar : res.message_en, !res.ok);
    if (res.output && !res.ok) console.error(res.output);
  } catch (e) {
    toast(t("error_prefix") + e, true);
  }
  loaded.dashboard = false;
  await loadClean();
}
$("#clean-rescan").addEventListener("click", loadClean);

/* ---------------- programs ---------------- */
let programs = [];
let programFilter = "all";
const iconCache = {};
async function loadPrograms() {
  $("#programs-loading").classList.remove("hidden");
  try {
    programs = await invoke("list_programs");
    loaded.programs = true;
    renderPrograms();
  } catch (e) {
    toast(t("error_prefix") + e, true);
  } finally {
    $("#programs-loading").classList.add("hidden");
  }
}
function renderPrograms() {
  const query = $("#program-search").value.trim().toLowerCase();
  const sort = $("#program-sort").value;
  let shown = programs.filter((p) => {
    if (programFilter === "unused" && p.usage !== "unused") return false;
    if (programFilter === "aur" && p.source !== "aur") return false;
    if (programFilter === "flatpak" && p.source !== "flatpak") return false;
    if (query) {
      const hay = (p.name + " " + p.display_name + " " + p.description).toLowerCase();
      if (!hay.includes(query)) return false;
    }
    return true;
  });
  shown.sort((a, b) => {
    if (sort === "size") return b.size_bytes - a.size_bytes;
    if (sort === "name") return a.display_name.localeCompare(b.display_name);
    if (sort === "install_date") return (a.install_date || 0) - (b.install_date || 0);
    return (a.last_used || 0) - (b.last_used || 0);
  });

  const totalSize = shown.reduce((s, p) => s + p.size_bytes, 0);
  $("#programs-summary").textContent = t("programs_shown", {
    n: shown.length, total: programs.length, size: fmtSize(totalSize),
  });
  $("#programs-empty").classList.toggle("hidden", shown.length > 0);

  const list = $("#programs-list");
  list.innerHTML = "";
  for (const p of shown.slice(0, 400)) {
    const row = el("div", "program-row");
    const iconBox = el("div", "program-icon");
    iconBox.appendChild(el("span", "letter", (p.display_name || p.name).charAt(0).toUpperCase()));
    row.appendChild(iconBox);
    if (p.icon_path) loadIcon(p.icon_path, iconBox);

    const main = el("div", "program-main");
    const nameRow = el("div", "program-name");
    nameRow.appendChild(document.createTextNode(p.display_name));
    const src = el("span", "source-pill source-" + p.source, p.source.toUpperCase());
    nameRow.appendChild(src);
    const usage = el("span", "usage-pill usage-" + p.usage, t("usage_" + p.usage));
    nameRow.appendChild(usage);
    if (p.name !== p.display_name) nameRow.appendChild(el("span", "pkg", p.name + " " + p.version));
    else nameRow.appendChild(el("span", "pkg", p.version));
    main.appendChild(nameRow);
    if (p.description) main.appendChild(el("div", "program-desc", p.description));
    const reasons = p.reasons.map((r) => t("reason_" + r)).join(" · ");
    if (reasons) main.appendChild(el("div", "program-reason", reasons));
    row.appendChild(main);

    const meta = el("div", "program-meta");
    meta.appendChild(el("b", null, fmtSize(p.size_bytes)));
    meta.appendChild(el("span", null, t("last_used") + ": " + fmtDate(p.last_used)));
    meta.appendChild(el("span", null, t("installed") + ": " + fmtDate(p.install_date)));
    row.appendChild(meta);

    const btn = el("button", "uninstall-btn", p.protected ? t("protected") : t("uninstall"));
    btn.disabled = p.protected;
    if (p.protected) btn.title = lang === "ar" ? p.protect_reason_ar : p.protect_reason_en;
    btn.addEventListener("click", () => uninstallFlow(p, btn));
    row.appendChild(btn);
    list.appendChild(row);
  }
}
async function loadIcon(path, box) {
  try {
    if (!iconCache[path]) iconCache[path] = await invoke("get_icon", { path });
    const img = document.createElement("img");
    img.src = iconCache[path];
    img.alt = "";
    box.innerHTML = "";
    box.appendChild(img);
  } catch (e) { /* keep letter fallback */ }
}
async function uninstallFlow(p, btn) {
  btn.disabled = true;
  try {
    const preview = await invoke("preview_uninstall", { id: p.id });
    const nodes = [];
    nodes.push(el("p", null, t("will_free", { size: fmtSize(preview.freed_bytes) })));
    const warning = lang === "ar" ? preview.warning_ar : preview.warning_en;
    if (warning) nodes.push(el("p", "warn-text", warning));
    if (preview.required_by.length) {
      nodes.push(el("p", "muted", t("required_by")));
      const ul = el("ul");
      for (const r of preview.required_by) ul.appendChild(el("li", null, r));
      nodes.push(ul);
    }
    if (preview.also_removed.length) {
      nodes.push(el("p", "muted", t("also_removed")));
      const ul = el("ul");
      for (const r of preview.also_removed) ul.appendChild(el("li", null, r));
      nodes.push(ul);
    }
    nodes.push(el("p", "muted", t("command_will_run")));
    nodes.push(el("div", "cmd-preview", preview.command_preview));
    if (preview.source !== "flatpak") nodes.push(el("p", "muted", t("password_note")));
    const ok = await confirmModal(
      t("confirm_uninstall_title", { name: p.display_name }), nodes, t("uninstall"));
    if (!ok) { btn.disabled = false; return; }
    btn.textContent = t("working");
    const res = await invoke("uninstall_program", { id: p.id });
    toast(lang === "ar" ? res.message_ar : res.message_en, !res.ok);
    if (res.output && !res.ok) console.error(res.output);
    loaded.dashboard = false;
    loaded.clean = false;
    await loadPrograms();
  } catch (e) {
    toast(t("error_prefix") + e, true);
    btn.disabled = false;
  }
}
$("#program-search").addEventListener("input", renderPrograms);
$("#program-sort").addEventListener("change", renderPrograms);
document.querySelectorAll("#program-filters .chip").forEach((chip) =>
  chip.addEventListener("click", () => {
    document.querySelectorAll("#program-filters .chip").forEach((c) => c.classList.remove("active"));
    chip.classList.add("active");
    programFilter = chip.dataset.filter;
    renderPrograms();
  }));
$("#programs-rescan").addEventListener("click", loadPrograms);

/* ---------------- files ---------------- */
let filesScan = null;
$("#files-scan").addEventListener("click", async () => {
  $("#files-loading").classList.remove("hidden");
  $("#files-content").classList.add("hidden");
  try {
    filesScan = await invoke("scan_files");
    loaded.files = true;
    renderFiles();
  } catch (e) {
    toast(t("error_prefix") + e, true);
  } finally {
    $("#files-loading").classList.add("hidden");
  }
});
function renderFiles() {
  const s = filesScan;
  if (!s) return;
  const wasted = s.duplicates.reduce((sum, g) => sum + g.wasted_bytes, 0);
  $("#files-summary").textContent = t("files_summary", {
    files: s.scanned_files.toLocaleString(lang === "ar" ? "ar-EG" : "en-GB"),
    size: fmtSize(s.scanned_bytes),
    truncated: s.truncated ? t("truncated_note") : "",
    wasted: fmtSize(wasted),
  });
  $("#files-content").classList.remove("hidden");

  const dupList = $("#duplicates-list");
  dupList.innerHTML = "";
  $("#duplicates-empty").classList.toggle("hidden", s.duplicates.length > 0);
  for (const group of s.duplicates) {
    const box = el("div", "dup-group");
    const head = el("div", "dup-head");
    head.appendChild(el("b", null, t("dup_copies", {
      n: group.files.length, size: fmtSize(group.bytes_each),
    })));
    const tag = el("span", "tag caution", t("dup_wasted", { size: fmtSize(group.wasted_bytes) }));
    head.appendChild(tag);
    box.appendChild(head);
    group.files.forEach((f, idx) => {
      const row = el("label", "dup-file");
      const cb = document.createElement("input");
      cb.type = "checkbox";
      cb.className = "dup-check";
      cb.dataset.path = f.path;
      cb.dataset.bytes = f.bytes;
      cb.checked = idx > 0;
      cb.addEventListener("change", updateTrashButton);
      row.appendChild(cb);
      row.appendChild(el("span", "path", f.path));
      if (idx === 0) row.appendChild(el("span", "keep-tag", t("keep_one")));
      box.appendChild(row);
    });
    dupList.appendChild(box);
  }

  const largest = $("#largest-list");
  largest.innerHTML = "";
  for (const f of s.largest) {
    const row = el("div", "file-row");
    row.appendChild(el("span", "path", f.path));
    row.appendChild(el("span", null, fmtDate(f.modified)));
    row.appendChild(el("b", null, fmtSize(f.bytes)));
    largest.appendChild(row);
  }
  updateTrashButton();
}
function updateTrashButton() {
  const chosen = document.querySelectorAll(".dup-check:checked");
  const btn = $("#trash-selected");
  btn.disabled = chosen.length === 0;
  btn.textContent = chosen.length
    ? t("selected_count", { n: chosen.length })
    : t("trash_selected");
}
$("#trash-selected").addEventListener("click", async () => {
  const chosen = Array.from(document.querySelectorAll(".dup-check:checked"));
  const paths = chosen.map((c) => c.dataset.path);
  const bytes = chosen.reduce((s, c) => s + Number(c.dataset.bytes), 0);
  const ok = await confirmModal(t("confirm_trash_title"),
    [el("p", null, t("confirm_trash_body", { n: paths.length, size: fmtSize(bytes) }))],
    t("trash_selected"));
  if (!ok) return;
  try {
    const res = await invoke("trash_files", { paths });
    toast(lang === "ar" ? res.message_ar : res.message_en, !res.ok);
    loaded.dashboard = false;
    $("#files-scan").click();
  } catch (e) {
    toast(t("error_prefix") + e, true);
  }
});

/* ---------------- language ---------------- */
function applyLang() {
  document.documentElement.lang = lang;
  document.documentElement.dir = lang === "ar" ? "rtl" : "ltr";
  document.querySelectorAll("[data-i18n]").forEach((e) => {
    e.textContent = t(e.dataset.i18n);
  });
  document.querySelectorAll("[data-i18n-ph]").forEach((e) => {
    e.placeholder = t(e.dataset.i18nPh);
  });
  const label = lang === "ar" ? "English" : "العربية";
  $("#lang-toggle").textContent = label;
  $("#lang-toggle-2").textContent = label;
  if (dashboardData) renderDashboard();
  if (loaded.clean) renderClean();
  if (loaded.programs) renderPrograms();
  if (filesScan) renderFiles();
}
function toggleLang() {
  lang = lang === "ar" ? "en" : "ar";
  applyLang();
}
$("#lang-toggle").addEventListener("click", toggleLang);
$("#lang-toggle-2").addEventListener("click", toggleLang);

/* ---------------- init ---------------- */
(async () => {
  applyLang();
  let start = "dashboard";
  try { start = await invoke("initial_page"); } catch (e) { /* default */ }
  goto(["dashboard", "clean", "programs", "files", "about"].includes(start) ? start : "dashboard");
})();
