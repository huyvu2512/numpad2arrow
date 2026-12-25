const I18N = {
  vi: {
    desc: 'Ứng dụng Windows siêu nhẹ viết bằng Rust giúp chuyển cụm phím Numpad (5 / 2 / 1 / 3) thành phím mũi tên.',
    navFeatures: 'Tính năng',
    navInstall: 'Hướng dẫn',
    heroTitle: 'Dùng Numpad thay<br />phím mũi tên.',
    heroSub: 'Biến cụm phím 5 / 2 / 1 / 3 thành bốn phím lên, xuống, trái, phải trên Windows. Bật tắt nhanh bằng F9, tùy chỉnh phím dễ dàng.',
    dlText: (v) => `Tải bản cài đặt (${v})`,
    dlUnit: 'lượt tải',
    demoIn: 'Khi bấm Numpad',
    demoOut: 'Phím mũi tên tương ứng',
    featTitle: 'Gọn nhẹ và dễ dùng',
    featSub: 'Những tính năng chính giúp bạn dùng Numpad thay phím mũi tên hằng ngày.',
    f1Title: 'Siêu nhẹ, phản hồi tức thì',
    f1Body: 'Viết bằng Rust cho Windows, chạy nền nhẹ nhàng và nhận phím gần như không có độ trễ.',
    f2Title: 'Chạy gọn dưới khay hệ thống',
    f2Body: 'Nhấn vào biểu tượng ở góc phải thanh tác vụ hoặc bấm <code>F9</code> để bật tắt nhanh bất cứ lúc nào.',
    f3Title: 'Đổi phím linh hoạt',
    f3Body: 'Chọn nhanh bố cục <code>5-2-1-3</code>, <code>8-2-4-6</code> hoặc <code>8-5-4-6</code>, hoặc tự gán lại từng phím và phím nóng theo ý muốn.',
    f4Title: 'Chống bấm nhầm',
    f4Body: 'Tùy chọn khóa các phím Numpad còn lại khi đang bật, đồng thời giữ tổ hợp phím <code>Shift</code> hoạt động bình thường.',
    f5Title: 'Hỗ trợ 5 ngôn ngữ',
    f5Body: 'Tự nhận diện ngôn ngữ Windows (Tiếng Việt, English, 日本語, 한국어, 中文) hoặc đổi thủ công trong Cài đặt.',
    f6Title: 'Góp ý ngay trong ứng dụng',
    f6Body: 'Gửi báo lỗi hoặc đề xuất tính năng trực tiếp từ giao diện chính mà không cần mở trình duyệt.',
    instTitle: 'Cài đặt nhanh',
    instSub: 'Chỉ mất vài bước để cài đặt và sử dụng trên Windows 10 / 11.',
    s1Title: 'Tải bộ cài đặt',
    s1Body: 'Nhấn nút tải ở trên để lấy file <code>Numpad2Arrow.exe</code> mới nhất.',
    s2Title: 'Cài đặt vào máy',
    s2Body: 'Mở file vừa tải và nhấn <b>Install</b>, có thể đổi thư mục cài đặt nếu muốn.',
    s3Title: 'Bắt đầu sử dụng',
    s3Body: 'Dùng <code>5 / 2 / 1 / 3</code> thay phím mũi tên. Khi đóng cửa sổ, ứng dụng sẽ thu gọn xuống khay hệ thống.',
    footLeft: 'Phát triển bởi <a href="https://huyvu2512.io.vn/" target="_blank" rel="noopener">Huy Vũ</a> · Giấy phép GPL-3.0',
    mobile: {
      f1Title: 'Siêu nhẹ',
      f1Body: 'Viết bằng Rust, phản hồi tức thì.',
      f2Title: 'Khay hệ thống',
      f2Body: 'Bấm icon hoặc <code>F9</code> để bật tắt.',
      f3Title: 'Đổi phím dễ',
      f3Body: 'Chọn <code>5-2-1-3</code>, <code>8-2-4-6</code>, <code>8-5-4-6</code>.',
      f4Title: 'Chống nhầm',
      f4Body: 'Khóa phím thừa, giữ phím <code>Shift</code>.',
      f5Title: '5 ngôn ngữ',
      f5Body: 'Tự nhận theo Windows hoặc tự chọn.',
      f6Title: 'Góp ý nhanh',
      f6Body: 'Báo lỗi, góp ý ngay trong app.',
      s1Title: 'Tải về',
      s1Body: 'Tải <code>Numpad2Arrow.exe</code> ở nút trên.',
      s2Title: 'Cài đặt',
      s2Body: 'Mở file và bấm <b>Install</b>.',
      s3Title: 'Sử dụng',
      s3Body: 'Dùng <code>5/2/1/3</code> thay mũi tên.',
    },
  },
  en: {
    desc: 'Lightweight Rust utility for Windows that turns Numpad keys (5 / 2 / 1 / 3) into standard arrow keys.',
    navFeatures: 'Features',
    navInstall: 'Guide',
    heroTitle: 'Use your Numpad<br />as arrow keys.',
    heroSub: 'Turn 5 / 2 / 1 / 3 into up, down, left, and right arrow keys on Windows. Toggle anytime with F9 and customize keys freely.',
    dlText: (v) => `Download Installer (${v})`,
    dlUnit: 'downloads',
    demoIn: 'Press on Numpad',
    demoOut: 'Mapped arrow keys',
    featTitle: 'Lightweight & effortless',
    featSub: 'Everything you need to replace arrow keys with your Numpad every day.',
    f1Title: 'Fast & minimal',
    f1Body: 'Built in Rust for Windows with a tiny memory footprint and near-zero input latency.',
    f2Title: 'System tray control',
    f2Body: 'Click the tray icon in the taskbar or press <code>F9</code> to toggle on and off anytime.',
    f3Title: 'Flexible key mapping',
    f3Body: 'Switch between <code>5-2-1-3</code>, <code>8-2-4-6</code>, and <code>8-5-4-6</code> layouts or remap any direction and hotkey.',
    f4Title: 'Prevent accidental presses',
    f4Body: 'Optionally lock unused Numpad keys while active and keep <code>Shift</code> combinations working naturally.',
    f5Title: '5 languages built in',
    f5Body: 'Follows your Windows language (Tiếng Việt, English, 日本語, 한국어, 中文) or switch manually in Settings.',
    f6Title: 'In-app feedback',
    f6Body: 'Send bug reports or feature suggestions directly from the app without opening a browser.',
    instTitle: 'Quick setup',
    instSub: 'Get up and running on Windows 10 / 11 in just a few steps.',
    s1Title: 'Download installer',
    s1Body: 'Click the download button above to get the latest <code>Numpad2Arrow.exe</code>.',
    s2Title: 'Install on Windows',
    s2Body: 'Open the downloaded file and click <b>Install</b>. You can choose a custom folder if needed.',
    s3Title: 'Start using',
    s3Body: 'Use <code>5 / 2 / 1 / 3</code> as arrow keys. Closing the window minimizes it neatly to the system tray.',
    footLeft: 'Built by <a href="https://huyvu2512.io.vn/" target="_blank" rel="noopener">Huy Vũ</a> · GPL-3.0 License',
    mobile: {
      f1Title: 'Fast & light',
      f1Body: 'Built in Rust, zero-lag response.',
      f2Title: 'System tray',
      f2Body: 'Click icon or press <code>F9</code> to toggle.',
      f3Title: 'Easy remap',
      f3Body: '<code>5-2-1-3</code>, <code>8-2-4-6</code>, <code>8-5-4-6</code>.',
      f4Title: 'Safe lock',
      f4Body: 'Lock extra keys, keep <code>Shift</code> working.',
      f5Title: '5 languages',
      f5Body: 'Auto-detects Windows or switch.',
      f6Title: 'Feedback',
      f6Body: 'Send reports right in the app.',
      s1Title: 'Download',
      s1Body: 'Get <code>Numpad2Arrow.exe</code> above.',
      s2Title: 'Install',
      s2Body: 'Open file & click <b>Install</b>.',
      s3Title: 'Use',
      s3Body: 'Use <code>5/2/1/3</code> as arrows.',
    },
  },
  ja: {
    desc: 'テンキー（5 / 2 / 1 / 3）をWindowsの矢印キーに変換する軽量Rustアプリ。',
    navFeatures: '機能',
    navInstall: 'ガイド',
    heroTitle: 'テンキーを<br />矢印キーに。',
    heroSub: 'Windowsで 5 / 2 / 1 / 3 を上下左右の矢印キーとして使えます。F9で素早く切り替え、キー変更も簡単です。',
    dlText: (v) => `インストーラーをダウンロード (${v})`,
    dlUnit: 'ダウンロード',
    demoIn: 'テンキー入力',
    demoOut: '対応する矢印キー',
    featTitle: '軽快でシンプル',
    featSub: 'テンキーを矢印キーとして快適に使うための主な機能。',
    f1Title: '超軽量・低遅延',
    f1Body: 'Windows向けRust製で、メモリ消費を抑えつつ入力遅延を最小限に抑えます。',
    f2Title: 'タスクトレイ常駐',
    f2Body: 'タスクトレイのアイコンまたは <code>F9</code> キーでいつでも素早くオン/オフを切り替えられます。',
    f3Title: '柔軟なキー設定',
    f3Body: '<code>5-2-1-3</code>・<code>8-2-4-6</code>・<code>8-5-4-6</code> の切り替えや、各方向・ホットキーの自由な割り当てに対応。',
    f4Title: '誤入力防止',
    f4Body: '有効時に他のテンキーをロックする設定や、<code>Shift</code> キーとの組み合わせ動作にも対応しています。',
    f5Title: '5言語対応',
    f5Body: 'Windowsの言語（Tiếng Việt, English, 日本語, 한국어, 中文）を自動判定し、設定から変更も可能です。',
    f6Title: 'アプリ内フィードバック',
    f6Body: 'ブラウザを開かずに、アプリ画面から直接バグ報告や機能要望を送信できます。',
    instTitle: 'かんたん導入',
    instSub: 'Windows 10 / 11 で数ステップですぐに使い始められます。',
    s1Title: 'インストーラーを取得',
    s1Body: '上のボタンから最新の <code>Numpad2Arrow.exe</code> をダウンロードします。',
    s2Title: 'PCにインストール',
    s2Body: 'ファイルを開いて <b>Install</b> をクリックします（保存先フォルダの変更も可能）。',
    s3Title: '利用開始',
    s3Body: '<code>5 / 2 / 1 / 3</code> が矢印キーとして動作します。ウィンドウを閉じるとトレイに格納されます。',
    footLeft: '開発: <a href="https://huyvu2512.io.vn/" target="_blank" rel="noopener">Huy Vũ</a> · GPL-3.0 ライセンス',
    mobile: {
      f1Title: '超軽量',
      f1Body: 'Rust製で低遅延。',
      f2Title: 'トレイ常駐',
      f2Body: 'アイコンか<code>F9</code>で切替。',
      f3Title: 'キー変更',
      f3Body: '<code>5-2-1-3</code>等に簡単設定。',
      f4Title: '誤入力防止',
      f4Body: '余分なキーをロック。',
      f5Title: '5言語対応',
      f5Body: 'Windows言語を自動認識。',
      f6Title: '要望送信',
      f6Body: 'アプリ内から直接報告。',
      s1Title: '取得',
      s1Body: '<code>Numpad2Arrow.exe</code>を入手。',
      s2Title: '導入',
      s2Body: '開いて<b>Install</b>を押す。',
      s3Title: '開始',
      s3Body: '<code>5/2/1/3</code>を矢印キーに。',
    },
  },
  ko: {
    desc: 'Windows에서 숫자 패드(5 / 2 / 1 / 3)를 방향키로 변환하는 가벼운 Rust 유틸리티.',
    navFeatures: '기능',
    navInstall: '설치 안내',
    heroTitle: '넘패드를<br />방향키처럼.',
    heroSub: 'Windows에서 5 / 2 / 1 / 3 키를 상하좌우 방향키로 사용하세요. F9로 빠르게 켜고 끄며 키 설정도 자유롭습니다.',
    dlText: (v) => `설치 파일 다운로드 (${v})`,
    dlUnit: '다운로드',
    demoIn: '넘패드 입력',
    demoOut: '출력 방향키',
    featTitle: '가볍고 간편한 사용성',
    featSub: '매일 넘패드를 방향키 대신 쓰기 위한 핵심 기능들입니다.',
    f1Title: '초경량 · 즉시 반응',
    f1Body: 'Windows용 Rust로 제작되어 메모리 점유율이 매우 낮고 입력 지연이 거의 없습니다.',
    f2Title: '시스템 트레이 상주',
    f2Body: '작업 표시줄 트레이 아이콘을 클릭하거나 <code>F9</code>를 눌러 언제든 빠르게 켜고 끌 수 있습니다.',
    f3Title: '자유로운 키 변경',
    f3Body: '<code>5-2-1-3</code> / <code>8-2-4-6</code> / <code>8-5-4-6</code> 프리셋을 고르거나 각 방향키와 단축키를 직접 지정할 수 있습니다.',
    f4Title: '오입력 방지',
    f4Body: '활성화 중 나머지 넘패드 키를 잠그고, <code>Shift</code> 조합 키도 정상적으로 동작하게 유지합니다.',
    f5Title: '5개 언어 지원',
    f5Body: 'Windows 언어(Tiếng Việt, English, 日本語, 한국어, 中文)를 자동 인식하며 설정에서 변경할 수 있습니다.',
    f6Title: '앱 내 피드백',
    f6Body: '브라우저를 열지 않고도 앱 메인 화면에서 바로 오류 제보나 기능 건의를 보낼 수 있습니다.',
    instTitle: '빠른 설치',
    instSub: 'Windows 10 / 11에서 몇 단계만으로 바로 사용할 수 있습니다.',
    s1Title: '설치 파일 받기',
    s1Body: '위 다운로드 버튼으로 최신 <code>Numpad2Arrow.exe</code>를 받습니다.',
    s2Title: '설치 진행',
    s2Body: '받은 파일을 실행하고 <b>Install</b>을 누르세요. 원하면 설치 경로도 바꿀 수 있습니다.',
    s3Title: '사용 시작',
    s3Body: '<code>5 / 2 / 1 / 3</code>을 방향키로 사용하세요. 창을 닫으면 시스템 트레이로 깔끔하게 숨겨집니다.',
    footLeft: '개발: <a href="https://huyvu2512.io.vn/" target="_blank" rel="noopener">Huy Vũ</a> · GPL-3.0 라이선스',
    mobile: {
      f1Title: '초경량',
      f1Body: 'Rust 제작, 빠른 반응.',
      f2Title: '트레이 상주',
      f2Body: '아이콘 또는 <code>F9</code>로 전환.',
      f3Title: '키 변경',
      f3Body: '<code>5-2-1-3</code> 등 자유 설정.',
      f4Title: '오입력 방지',
      f4Body: '남은 키 잠금, <code>Shift</code> 유지.',
      f5Title: '5개 언어',
      f5Body: 'Windows 언어 자동 적용.',
      f6Title: '피드백',
      f6Body: '앱 내에서 바로 제보.',
      s1Title: '다운로드',
      s1Body: '위에서 <code>Numpad2Arrow.exe</code> 받기.',
      s2Title: '설치',
      s2Body: '실행 후 <b>Install</b> 클릭.',
      s3Title: '사용',
      s3Body: '<code>5/2/1/3</code>을 방향키로.',
    },
  },
  zh: {
    desc: '基于 Rust 开发的轻量 Windows 工具，将小键盘（5 / 2 / 1 / 3）映射为标准方向键。',
    navFeatures: '功能',
    navInstall: '安装指南',
    heroTitle: '用小键盘<br />替代方向键。',
    heroSub: '在 Windows 上将 5 / 2 / 1 / 3 变成上、下、左、右方向键。按 F9 快速开关，按键可自由定制。',
    dlText: (v) => `下载安装程序 (${v})`,
    dlUnit: '次下载',
    demoIn: '按下小键盘',
    demoOut: '对应方向键',
    featTitle: '轻量顺手',
    featSub: '日常用小键盘替代方向键所需的核心功能。',
    f1Title: '超轻量、低延迟',
    f1Body: '使用 Rust 原生编写，后台占用极低，按键响应几乎无延迟。',
    f2Title: '系统托盘运行',
    f2Body: '点击任务栏右下角图标或按 <code>F9</code>，随时快速开启或暂停。',
    f3Title: '灵活改键',
    f3Body: '支持一键切换 <code>5-2-1-3</code>、<code>8-2-4-6</code> 或 <code>8-5-4-6</code> 布局，也可自定义每个方向键与快捷键。',
    f4Title: '防误触保护',
    f4Body: '开启时可选择锁定其余小键盘按键，并保持 <code>Shift</code> 组合键正常工作。',
    f5Title: '支持 5 种语言',
    f5Body: '自动识别 Windows 系统语言（Tiếng Việt, English, 日本語, 한국어, 中文），也可在设置中手动切换。',
    f6Title: '应用内反馈',
    f6Body: '无需打开浏览器，直接在主界面即可提交问题反馈或功能建议。',
    instTitle: '快速安装',
    instSub: '只需几步即可在 Windows 10 / 11 上安装使用。',
    s1Title: '下载安装程序',
    s1Body: '点击上方下载按钮获取最新版 <code>Numpad2Arrow.exe</code>。',
    s2Title: '安装到电脑',
    s2Body: '打开文件并点击 <b>Install</b>，如有需要可自选安装目录。',
    s3Title: '开始使用',
    s3Body: '使用 <code>5 / 2 / 1 / 3</code> 替代方向键。关闭窗口后程序会自动最小化到系统托盘。',
    footLeft: '开发者：<a href="https://huyvu2512.io.vn/" target="_blank" rel="noopener">Huy Vũ</a> · GPL-3.0 协议',
    mobile: {
      f1Title: '超轻量',
      f1Body: 'Rust 编写，响应极快。',
      f2Title: '托盘运行',
      f2Body: '点图标或按 <code>F9</code> 开关。',
      f3Title: '灵活改键',
      f3Body: '支持 <code>5-2-1-3</code> 与自定义。',
      f4Title: '防误触',
      f4Body: '锁定多余键，保留 <code>Shift</code>。',
      f5Title: '5 种语言',
      f5Body: '自动跟随系统语言。',
      f6Title: '快速反馈',
      f6Body: '应用内直接提交建议。',
      s1Title: '下载',
      s1Body: '获取上方 <code>Numpad2Arrow.exe</code>。',
      s2Title: '安装',
      s2Body: '打开并点击 <b>Install</b>。',
      s3Title: '使用',
      s3Body: '用 <code>5/2/1/3</code> 当方向键。',
    },
  },
};

let currentVer = 'v1.0.6';
let currentLang = 'vi';

const SUN_SVG = '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/></svg>';
const MOON_SVG = '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/></svg>';

function applyTheme(theme) {
  document.documentElement.setAttribute('data-theme', theme);
  const btn = document.getElementById('theme-toggle');
  if (btn) btn.innerHTML = theme === 'light' ? MOON_SVG : SUN_SVG;
}

function initTheme() {
  const mq = window.matchMedia('(prefers-color-scheme: light)');
  const saved = localStorage.getItem('n2a_theme');
  applyTheme(saved || (mq.matches ? 'light' : 'dark'));

  mq.addEventListener('change', (e) => {
    if (!localStorage.getItem('n2a_theme')) {
      applyTheme(e.matches ? 'light' : 'dark');
    }
  });

  const btn = document.getElementById('theme-toggle');
  if (btn) {
    btn.addEventListener('click', () => {
      const next = document.documentElement.getAttribute('data-theme') === 'light' ? 'dark' : 'light';
      localStorage.setItem('n2a_theme', next);
      applyTheme(next);
    });
  }
}

function detectBrowserLang() {
  const langs = navigator.languages && navigator.languages.length ? navigator.languages : [navigator.language || 'en'];
  for (const l of langs) {
    const code = l.toLowerCase().split('-')[0];
    if (I18N[code]) return code;
  }
  return 'en';
}

const LANG_NAMES = {
  vi: 'Tiếng Việt',
  en: 'English',
  ja: '日本語',
  ko: '한국어',
  zh: '中文',
};

const mobileMq = window.matchMedia('(max-width: 640px)');

function applyLang(lang) {
  currentLang = I18N[lang] ? lang : 'en';
  const t = I18N[currentLang];
  const m = mobileMq.matches && t.mobile ? t.mobile : null;
  document.documentElement.lang = currentLang;

  const metaDesc = document.querySelector('meta[name="description"]');
  if (metaDesc) metaDesc.setAttribute('content', t.desc);

  document.querySelectorAll('[data-i18n]').forEach((el) => {
    const key = el.dataset.i18n;
    const val = (m && m[key]) || t[key];
    if (val) el.textContent = val;
  });
  document.querySelectorAll('[data-i18n-html]').forEach((el) => {
    const key = el.dataset.i18nHtml;
    const val = (m && m[key]) || t[key];
    if (val) el.innerHTML = val;
  });

  const dlText = document.getElementById('dl-text');
  if (dlText) dlText.textContent = t.dlText(currentVer);

  const label = document.getElementById('lang-label');
  if (label) label.textContent = LANG_NAMES[currentLang];
  document.querySelectorAll('.lang-opt').forEach((opt) => {
    opt.classList.toggle('active', opt.dataset.lang === currentLang);
  });
}

function initLang() {
  const saved = localStorage.getItem('n2a_lang');
  applyLang(saved && I18N[saved] ? saved : detectBrowserLang());
  mobileMq.addEventListener('change', () => applyLang(currentLang));

  const dd = document.getElementById('lang-dd');
  const btn = document.getElementById('lang-btn');
  const menu = document.getElementById('lang-menu');
  if (!dd || !btn || !menu) return;

  const setOpen = (open) => {
    menu.hidden = !open;
    btn.setAttribute('aria-expanded', String(open));
  };

  btn.addEventListener('click', (e) => {
    e.stopPropagation();
    setOpen(menu.hidden);
  });

  menu.querySelectorAll('.lang-opt').forEach((opt) => {
    opt.addEventListener('click', () => {
      const lang = opt.dataset.lang;
      localStorage.setItem('n2a_lang', lang);
      applyLang(lang);
      setOpen(false);
    });
  });

  document.addEventListener('click', (e) => {
    if (!dd.contains(e.target)) setOpen(false);
  });
  window.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') setOpen(false);
  });
}

const keyMap = {
  '5': 'up',
  '2': 'down',
  '1': 'left',
  '3': 'right',
  Clear: 'up',
  Digit5: 'up',
  Digit2: 'down',
  Digit1: 'left',
  Digit3: 'right',
  Numpad5: 'up',
  Numpad2: 'down',
  Numpad1: 'left',
  Numpad3: 'right',
  ArrowUp: 'up',
  ArrowDown: 'down',
  ArrowLeft: 'left',
  ArrowRight: 'right',
};

function flash(dir, on) {
  document.querySelectorAll(`[data-map="${dir}"], [data-out="${dir}"]`).forEach((el) => {
    el.classList.toggle('pressed', on);
  });
}

document.querySelectorAll('[data-map], [data-out]').forEach((el) => {
  const dir = el.dataset.map || el.dataset.out;
  el.addEventListener('pointerdown', () => flash(dir, true));
  el.addEventListener('pointerup', () => flash(dir, false));
  el.addEventListener('pointerleave', () => flash(dir, false));
  el.addEventListener('pointercancel', () => flash(dir, false));
});

window.addEventListener('keydown', (e) => {
  const d = keyMap[e.code] || keyMap[e.key];
  if (!d) return;
  if (e.code.startsWith('Arrow') || e.key.startsWith('Arrow')) e.preventDefault();
  flash(d, true);
});

window.addEventListener('keyup', (e) => {
  const d = keyMap[e.code] || keyMap[e.key];
  if (d) flash(d, false);
});

window.addEventListener('blur', () => {
  document.querySelectorAll('.key.pressed').forEach((el) => el.classList.remove('pressed'));
});

function animateCount(el, target) {
  const duration = 900;
  const start = performance.now();
  const step = (now) => {
    const p = Math.min(1, (now - start) / duration);
    const eased = 1 - Math.pow(1 - p, 3);
    el.textContent = Math.round(target * eased).toLocaleString();
    if (p < 1) requestAnimationFrame(step);
  };
  requestAnimationFrame(step);
}

async function syncLatestVersion() {
  let ver = null;
  let setupUrl = null;
  let totalDownloads = null;

  try {
    const res = await fetch('/api/stats', { cache: 'no-store' });
    if (res.ok) {
      const data = await res.json();
      ver = data.version || null;
      setupUrl = data.downloadUrl || null;
      if (typeof data.totalDownloads === 'number') {
        totalDownloads = data.totalDownloads;
      }
    }
  } catch {
    // Fallback to direct GitHub API when running locally without /api/stats
  }

  if (!ver) {
    const repo = 'huyvu2512/numpad2arrow';
    const opts = {
      cache: 'no-store',
      headers: { Accept: 'application/vnd.github+json' },
    };

    const endpoints = [
      `https://api.github.com/repos/${repo}/releases?per_page=20`,
      `https://api.github.com/repos/${repo}/releases/latest`,
      `https://api.github.com/repos/${repo}/tags?per_page=1`,
    ];

    for (const url of endpoints) {
      try {
        const res = await fetch(url, opts);
        if (!res.ok) continue;
        const json = await res.json();
        const list = Array.isArray(json) ? json : [json];
        const item = list.find((r) => r && !r.draft) || list[0];
        if (!item) continue;

        ver = item.tag_name || item.name || null;
        if (Array.isArray(item.assets)) {
          const exe =
            item.assets.find((a) => /^Numpad2Arrow\.exe$/i.test(a.name)) ||
            item.assets.find((a) => /\.exe$/i.test(a.name));
          if (exe && exe.browser_download_url) setupUrl = exe.browser_download_url;
        }

        if (list.some((r) => Array.isArray(r.assets))) {
          totalDownloads = list.reduce(
            (sum, rel) =>
              sum +
              (Array.isArray(rel.assets)
                ? rel.assets.reduce((s, a) => s + (a.download_count || 0), 0)
                : 0),
            0
          );
        }
        if (ver) break;
      } catch {
        // Try next fallback endpoint
      }
    }
  }

  if (ver) {
    currentVer = ver;
    const dlText = document.getElementById('dl-text');
    const dlBtn = document.getElementById('btn-download');
    if (dlText) dlText.textContent = I18N[currentLang].dlText(currentVer);
    if (dlBtn && setupUrl) dlBtn.href = setupUrl;
  }

  if (totalDownloads !== null) {
    const stat = document.getElementById('dl-stat');
    const countEl = document.getElementById('dl-count');
    if (stat && countEl) {
      stat.hidden = false;
      animateCount(countEl, totalDownloads);
    }
  }
}

initTheme();
initLang();
syncLatestVersion();
