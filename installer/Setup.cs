using System;
using System.Diagnostics;
using System.Drawing;
using System.Globalization;
using System.IO;
using System.Reflection;
using System.Windows.Forms;
using Microsoft.Win32;

namespace Numpad2ArrowSetup
{
    internal static class Program
    {
        private const string AppName = "Numpad Arrow";
        private const string FolderName = "numpad2arrow";
        private const string AppVersion = "1.0.6";
        private const string UninstallRegPath = @"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\numpad2arrow";
        private static readonly string DefaultInstallDir = Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), FolderName);

        [STAThread]
        private static void Main(string[] args)
        {
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);

            if (args.Length > 0 && args[0].Equals("/uninstall", StringComparison.OrdinalIgnoreCase))
            {
                RunUninstall();
                return;
            }
            if (args.Length > 0 && args[0].Equals("/update", StringComparison.OrdinalIgnoreCase))
            {
                string targetDir = args.Length > 1 ? args[1] : null;
                RunSilentUpdate(targetDir);
                return;
            }

            Application.Run(new SetupForm());
        }

        private static void RunSilentUpdate(string targetDir)
        {
            var t = GetTexts(DetectLang());
            try
            {
                string installDir = targetDir;
                if (string.IsNullOrWhiteSpace(installDir))
                {
                    using (var key = Registry.LocalMachine.OpenSubKey(UninstallRegPath))
                    {
                        installDir = key != null ? key.GetValue("InstallLocation") as string : null;
                    }
                }
                if (string.IsNullOrWhiteSpace(installDir))
                {
                    installDir = DefaultInstallDir;
                }
                installDir = installDir.Trim().TrimEnd('\\');

                KillRunningApp();
                Directory.CreateDirectory(installDir);

                string exeDest = Path.Combine(installDir, "Numpad2Arrow.exe");
                string icoDest = Path.Combine(installDir, "logo.ico");
                string uninstDest = Path.Combine(installDir, "Uninstall.exe");
                string selfPath = Process.GetCurrentProcess().MainModule.FileName;

                ExtractResourceTo("Numpad2Arrow.exe", exeDest);
                ExtractResourceTo("logo.ico", icoDest);
                TryDeleteFile(Path.Combine(installDir, "enable_numpad_arrows.reg"));
                TryDeleteFile(Path.Combine(installDir, "restore_default.reg"));
                CleanupOldTempUpdaters(selfPath);
                TryRemoveLegacyScancodeMap();

                if (!string.Equals(selfPath, uninstDest, StringComparison.OrdinalIgnoreCase))
                {
                    File.Copy(selfPath, uninstDest, true);
                }

                // Refresh startup task only if user already has it enabled
                if (HasStartupTask())
                {
                    CreateStartupTask(exeDest);
                }

                using (var key = Registry.LocalMachine.CreateSubKey(UninstallRegPath))
                {
                    key.SetValue("DisplayName", AppName);
                    key.SetValue("DisplayVersion", AppVersion);
                    key.SetValue("Publisher", "Huy Vu");
                    key.SetValue("DisplayIcon", icoDest);
                    key.SetValue("InstallLocation", installDir);
                    key.SetValue("UninstallString", "\"" + uninstDest + "\" /uninstall");
                    key.SetValue("NoModify", 1, RegistryValueKind.DWord);
                    key.SetValue("NoRepair", 1, RegistryValueKind.DWord);
                }

                Process.Start(new ProcessStartInfo(exeDest, "--show-panel") { WorkingDirectory = installDir });

                // Clean up temporary updater exe if running from TEMP
                string tempRoot = Path.GetTempPath().TrimEnd('\\');
                if (selfPath.StartsWith(tempRoot, StringComparison.OrdinalIgnoreCase))
                {
                    try
                    {
                        Process.Start(new ProcessStartInfo("cmd.exe",
                            "/c ping 127.0.0.1 -n 3 >nul & del /f /q \"" + selfPath + "\"")
                        {
                            CreateNoWindow = true,
                            UseShellExecute = false
                        });
                    }
                    catch { }
                }
            }
            catch (Exception ex)
            {
                MessageBox.Show(t.Fail + ex.Message, AppName, MessageBoxButtons.OK, MessageBoxIcon.Error);
            }
        }

        internal static bool HasStartupTask()
        {
            try
            {
                using (var p = Process.Start(new ProcessStartInfo("schtasks.exe", "/Query /TN \"numpad2arrow\"")
                {
                    CreateNoWindow = true,
                    UseShellExecute = false
                }))
                {
                    if (p != null)
                    {
                        p.WaitForExit(3000);
                        return p.ExitCode == 0;
                    }
                }
            }
            catch { }
            return false;
        }

        internal static void ExtractResourceTo(string name, string destPath)
        {
            using (Stream s = Assembly.GetExecutingAssembly().GetManifestResourceStream(name))
            {
                if (s == null) throw new Exception("Missing embedded resource: " + name);
                using (FileStream fs = File.Create(destPath))
                {
                    s.CopyTo(fs);
                }
            }
        }

        private static void RunUninstall()
        {
            var t = GetTexts(DetectLang());
            var res = MessageBox.Show(
                t.UninstallAsk,
                t.UninstallTitle,
                MessageBoxButtons.YesNo,
                MessageBoxIcon.Question);
            if (res != DialogResult.Yes) return;

            KillRunningApp();
            RunHidden("schtasks.exe", "/Delete /TN \"numpad2arrow\" /F");

            TryDeleteDir(Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.CommonPrograms), FolderName));
            TryDeleteDir(Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.CommonPrograms), AppName));

            TryDeleteFile(Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.CommonDesktopDirectory), AppName + ".lnk"));
            TryDeleteFile(Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.CommonDesktopDirectory), "numpad2arrow.lnk"));

            try { Registry.LocalMachine.DeleteSubKeyTree(UninstallRegPath, false); } catch { }

            bool removedDriverMap = false;
            try
            {
                using (var kbKey = Registry.LocalMachine.OpenSubKey(@"SYSTEM\CurrentControlSet\Control\Keyboard Layout", true))
                {
                    if (kbKey != null && kbKey.GetValue("Scancode Map") != null)
                    {
                        kbKey.DeleteValue("Scancode Map", false);
                        removedDriverMap = true;
                    }
                }
            }
            catch { }

            string installDir = AppDomain.CurrentDomain.BaseDirectory.TrimEnd('\\');
            try
            {
                Process.Start(new ProcessStartInfo("cmd.exe",
                    "/c ping 127.0.0.1 -n 3 >nul & rmdir /s /q \"" + installDir + "\"")
                {
                    CreateNoWindow = true,
                    UseShellExecute = false
                });
            }
            catch { }

            if (removedDriverMap)
            {
                var r = MessageBox.Show(
                    t.UninstallRestartAsk,
                    t.UninstallTitle,
                    MessageBoxButtons.YesNo,
                    MessageBoxIcon.Question);
                if (r == DialogResult.Yes)
                {
                    RunHidden("shutdown.exe", "/r /t 0");
                    return;
                }
            }

            try
            {
                Process.Start(new ProcessStartInfo("https://numpad.huyvu2512.io.vn/goodbye")
                {
                    UseShellExecute = true
                });
            }
            catch { }
        }

        internal static void KillRunningApp()
        {
            int selfId = Process.GetCurrentProcess().Id;
            foreach (var p in Process.GetProcessesByName("Numpad2Arrow"))
            {
                if (p.Id == selfId) continue;
                try { p.Kill(); p.WaitForExit(3000); } catch { }
            }
            System.Threading.Thread.Sleep(150);
        }

        internal static void CreateStartupTask(string exePath)
        {
            string xmlPath = Path.Combine(Path.GetTempPath(), "numpad2arrow_task.xml");
            try
            {
                string escapedExe = System.Security.SecurityElement.Escape(exePath);
                string escapedDir = System.Security.SecurityElement.Escape(Path.GetDirectoryName(exePath) ?? "");
                string xml =
                    "<?xml version=\"1.0\" encoding=\"UTF-16\"?>\r\n" +
                    "<Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">\r\n" +
                    "  <Triggers><LogonTrigger><Enabled>true</Enabled></LogonTrigger></Triggers>\r\n" +
                    "  <Principals><Principal id=\"Author\"><LogonType>InteractiveToken</LogonType><RunLevel>HighestAvailable</RunLevel></Principal></Principals>\r\n" +
                    "  <Settings>\r\n" +
                    "    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>\r\n" +
                    "    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>\r\n" +
                    "    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>\r\n" +
                    "    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>\r\n" +
                    "    <AllowStartOnDemand>true</AllowStartOnDemand>\r\n" +
                    "    <Enabled>true</Enabled>\r\n" +
                    "  </Settings>\r\n" +
                    "  <Actions Context=\"Author\"><Exec><Command>\"" + escapedExe + "\"</Command><Arguments>--autostart</Arguments><WorkingDirectory>" + escapedDir + "</WorkingDirectory></Exec></Actions>\r\n" +
                    "</Task>";
                File.WriteAllText(xmlPath, xml, System.Text.Encoding.Unicode);
                RunHidden("schtasks.exe", "/Create /TN \"numpad2arrow\" /XML \"" + xmlPath + "\" /F");
            }
            catch
            {
                RunHidden("schtasks.exe",
                    "/Create /TN \"numpad2arrow\" /TR \"\\\"" + exePath + "\\\"\" /SC ONLOGON /RL HIGHEST /F");
            }
            finally
            {
                TryDeleteFile(xmlPath);
            }
        }

        internal static void RunHidden(string exe, string args)
        {
            try
            {
                using (var p = Process.Start(new ProcessStartInfo(exe, args)
                {
                    CreateNoWindow = true,
                    UseShellExecute = false
                }))
                {
                    if (p != null) p.WaitForExit(3000);
                }
            }
            catch { }
        }

        private static void TryDeleteFile(string path)
        {
            try { if (File.Exists(path)) File.Delete(path); } catch { }
        }

        private static void TryDeleteDir(string path)
        {
            try { if (Directory.Exists(path)) Directory.Delete(path, true); } catch { }
        }

        internal static void CleanupOldTempUpdaters(string selfPath)
        {
            try
            {
                string tempDir = Path.GetTempPath();
                foreach (var file in Directory.GetFiles(tempDir, "Numpad2Arrow-Update-*.exe"))
                {
                    if (!string.Equals(file, selfPath, StringComparison.OrdinalIgnoreCase))
                    {
                        TryDeleteFile(file);
                    }
                }
            }
            catch { }
        }

        internal static bool TryRemoveLegacyScancodeMap()
        {
            try
            {
                using (var kbKey = Registry.LocalMachine.OpenSubKey(@"SYSTEM\CurrentControlSet\Control\Keyboard Layout", true))
                {
                    if (kbKey != null && kbKey.GetValue("Scancode Map") != null)
                    {
                        kbKey.DeleteValue("Scancode Map", false);
                        return true;
                    }
                }
            }
            catch { }
            return false;
        }

        internal sealed class Texts
        {
            public string FormTitle, Sub, InstallTo, BrowseTip, BrowseDesc;
            public string StartMenu, Desktop, Startup, Launch, Install, Installing, Fail;
            public string UninstallTitle, UninstallAsk, UninstallRestartAsk;
        }

        internal static string DetectLang()
        {
            string iso = CultureInfo.CurrentUICulture.TwoLetterISOLanguageName.ToLowerInvariant();
            if (iso == "vi" || iso == "en" || iso == "ja" || iso == "ko" || iso == "zh") return iso;
            return "en";
        }

        internal static Texts GetTexts(string lang)
        {
            switch (lang)
            {
                case "vi":
                    return new Texts
                    {
                        FormTitle = "Cài đặt Numpad Arrow",
                        Sub = "bởi Huy Vũ",
                        InstallTo = "Cài vào: ",
                        BrowseTip = "Chọn thư mục cài đặt",
                        BrowseDesc = "Chọn thư mục cài đặt Numpad Arrow",
                        StartMenu = "Tạo lối tắt trong Start Menu",
                        Desktop = "Tạo lối tắt ngoài Desktop",
                        Startup = "Tự chạy khi khởi động Windows",
                        Launch = "Mở Numpad Arrow sau khi cài",
                        Install = "Cài đặt",
                        Installing = "Đang cài...",
                        Fail = "Cài đặt thất bại: ",
                        UninstallTitle = "Gỡ cài đặt Numpad Arrow",
                        UninstallAsk = "Bạn có muốn gỡ cài đặt Numpad Arrow không?",
                        UninstallRestartAsk = "Đã gỡ cài đặt và khôi phục bàn phím gốc (Scancode Map).\nBạn có muốn khởi động lại máy ngay để hoàn tất không?"
                    };
                case "ja":
                    return new Texts
                    {
                        FormTitle = "Numpad Arrow セットアップ",
                        Sub = "by Huy Vu",
                        InstallTo = "インストール先: ",
                        BrowseTip = "インストール先を変更",
                        BrowseDesc = "インストール先フォルダを選択",
                        StartMenu = "スタートメニューにショートカットを作成",
                        Desktop = "デスクトップにショートカットを作成",
                        Startup = "Windows 起動時に自動実行",
                        Launch = "インストール後に Numpad Arrow を起動",
                        Install = "インストール",
                        Installing = "インストール中...",
                        Fail = "インストールに失敗しました: ",
                        UninstallTitle = "Numpad Arrow アンインストール",
                        UninstallAsk = "Numpad Arrow をアンインストールしますか？",
                        UninstallRestartAsk = "アンインストールし、キーボード設定を元に戻しました。\n今すぐ再起動して完了しますか？"
                    };
                case "ko":
                    return new Texts
                    {
                        FormTitle = "Numpad Arrow 설치",
                        Sub = "by Huy Vu",
                        InstallTo = "설치 경로: ",
                        BrowseTip = "설치 폴더 변경",
                        BrowseDesc = "설치할 폴더를 선택하세요",
                        StartMenu = "시작 메뉴 바로 가기 만들기",
                        Desktop = "바탕 화면 바로 가기 만들기",
                        Startup = "Windows 시작 시 자동 실행",
                        Launch = "설치 후 Numpad Arrow 실행",
                        Install = "설치",
                        Installing = "설치 중...",
                        Fail = "설치 실패: ",
                        UninstallTitle = "Numpad Arrow 제거",
                        UninstallAsk = "Numpad Arrow를 제거하시겠습니까?",
                        UninstallRestartAsk = "제거가 완료되었고 기본 키보드 설정이 복원되었습니다.\n지금 재시작하여 완료할까요?"
                    };
                case "zh":
                    return new Texts
                    {
                        FormTitle = "Numpad Arrow 安装",
                        Sub = "作者：Huy Vu",
                        InstallTo = "安装到：",
                        BrowseTip = "更改安装目录",
                        BrowseDesc = "选择安装目录",
                        StartMenu = "创建开始菜单快捷方式",
                        Desktop = "创建桌面快捷方式",
                        Startup = "开机自动启动",
                        Launch = "安装后启动 Numpad Arrow",
                        Install = "安装",
                        Installing = "正在安装...",
                        Fail = "安装失败：",
                        UninstallTitle = "卸载 Numpad Arrow",
                        UninstallAsk = "确定要卸载 Numpad Arrow 吗？",
                        UninstallRestartAsk = "已卸载并恢复默认键盘映射 (Scancode Map)。\n是否立即重启电脑以生效？"
                    };
                default:
                    return new Texts
                    {
                        FormTitle = "Numpad Arrow Setup",
                        Sub = "by Huy Vu",
                        InstallTo = "Install to: ",
                        BrowseTip = "Change install folder",
                        BrowseDesc = "Select installation folder",
                        StartMenu = "Create Start Menu shortcut",
                        Desktop = "Create Desktop shortcut",
                        Startup = "Run at Windows startup",
                        Launch = "Launch Numpad Arrow after install",
                        Install = "Install",
                        Installing = "Installing...",
                        Fail = "Installation failed: ",
                        UninstallTitle = "Numpad Arrow Uninstall",
                        UninstallAsk = "Do you want to uninstall Numpad Arrow?",
                        UninstallRestartAsk = "Uninstalled and restored default keyboard layout (Scancode Map).\nRestart Windows now to complete?"
                    };
            }
        }

        private sealed class SetupForm : Form
        {
            private string _installDir = DefaultInstallDir;
            private string _lang = DetectLang();
            private Texts _t;
            private readonly Label _lblSub;
            private readonly Label _lblPath;
            private readonly Button _btnBrowse;
            private readonly ToolTip _tip;
            private readonly CheckBox _chkStartMenu;
            private readonly CheckBox _chkDesktop;
            private readonly CheckBox _chkStartup;
            private readonly CheckBox _chkLaunch;
            private readonly Button _btnInstall;
            private readonly ComboBox _cmbLang;

            private static readonly string[] LangCodes = { "vi", "en", "ja", "ko", "zh" };
            private static readonly string[] LangNames = { "Tiếng Việt", "English", "日本語", "한국어", "中文" };

            public SetupForm()
            {
                _t = GetTexts(_lang);
                FormBorderStyle = FormBorderStyle.FixedDialog;
                MaximizeBox = false;
                StartPosition = FormStartPosition.CenterScreen;
                ClientSize = new Size(420, 290);
                BackColor = Color.White;
                Font = new Font("Segoe UI", 9.5f);

                using (Stream s = Assembly.GetExecutingAssembly().GetManifestResourceStream("logo.ico"))
                {
                    if (s != null) Icon = new Icon(s, new Size(32, 32));
                }

                var pic = new PictureBox
                {
                    Location = new Point(24, 20),
                    Size = new Size(48, 48),
                    SizeMode = PictureBoxSizeMode.Zoom
                };
                using (Stream s = Assembly.GetExecutingAssembly().GetManifestResourceStream("logo.png"))
                {
                    if (s != null) pic.Image = Image.FromStream(s);
                }
                Controls.Add(pic);

                var lblTitle = new Label
                {
                    Text = "Numpad Arrow",
                    Font = new Font("Segoe UI", 14f, FontStyle.Bold),
                    Location = new Point(84, 20),
                    AutoSize = true
                };
                Controls.Add(lblTitle);

                _lblSub = new Label
                {
                    ForeColor = Color.FromArgb(100, 108, 120),
                    Location = new Point(86, 48),
                    AutoSize = true
                };
                Controls.Add(_lblSub);

                _cmbLang = new ComboBox
                {
                    DropDownStyle = ComboBoxStyle.DropDownList,
                    Location = new Point(304, 22),
                    Size = new Size(92, 24),
                    Font = new Font("Segoe UI", 8.5f)
                };
                _cmbLang.Items.AddRange(LangNames);
                _cmbLang.SelectedIndex = Array.IndexOf(LangCodes, _lang);
                _cmbLang.SelectedIndexChanged += (s, e) =>
                {
                    if (_cmbLang.SelectedIndex >= 0)
                    {
                        _lang = LangCodes[_cmbLang.SelectedIndex];
                        ApplyLang();
                    }
                };
                Controls.Add(_cmbLang);

                _lblPath = new Label
                {
                    ForeColor = Color.FromArgb(75, 82, 95),
                    Location = new Point(24, 86),
                    Size = new Size(372, 22),
                    AutoEllipsis = true
                };
                Controls.Add(_lblPath);

                _btnBrowse = new Button
                {
                    Text = "\uD83D\uDD27",
                    Location = new Point(24, 238),
                    Size = new Size(34, 34),
                    BackColor = Color.FromArgb(244, 245, 247),
                    ForeColor = Color.FromArgb(40, 44, 52),
                    FlatStyle = FlatStyle.Flat,
                    Cursor = Cursors.Hand
                };
                _btnBrowse.FlatAppearance.BorderColor = Color.FromArgb(220, 224, 232);
                _tip = new ToolTip();
                _btnBrowse.Click += OnBrowseClick;
                Controls.Add(_btnBrowse);

                _chkStartMenu = new CheckBox { Checked = true, Location = new Point(26, 118), AutoSize = true };
                _chkDesktop = new CheckBox { Checked = false, Location = new Point(26, 146), AutoSize = true };
                _chkStartup = new CheckBox { Checked = true, Location = new Point(26, 174), AutoSize = true };
                _chkLaunch = new CheckBox { Checked = true, Location = new Point(26, 202), AutoSize = true };

                Controls.Add(_chkStartMenu);
                Controls.Add(_chkDesktop);
                Controls.Add(_chkStartup);
                Controls.Add(_chkLaunch);

                _btnInstall = new Button
                {
                    Location = new Point(296, 238),
                    Size = new Size(100, 34),
                    BackColor = Color.FromArgb(22, 24, 29),
                    ForeColor = Color.White,
                    FlatStyle = FlatStyle.Flat,
                    Cursor = Cursors.Hand
                };
                _btnInstall.FlatAppearance.BorderSize = 0;
                _btnInstall.FlatAppearance.MouseOverBackColor = Color.FromArgb(44, 48, 58);
                _btnInstall.FlatAppearance.MouseDownBackColor = Color.FromArgb(62, 68, 82);
                _btnInstall.Click += OnInstallClick;
                Controls.Add(_btnInstall);
                AcceptButton = _btnInstall;

                ApplyLang();
            }

            private void ApplyLang()
            {
                _t = GetTexts(_lang);
                Text = _t.FormTitle;
                _lblSub.Text = _t.Sub;
                _lblPath.Text = _t.InstallTo + _installDir;
                _tip.SetToolTip(_btnBrowse, _t.BrowseTip);
                _chkStartMenu.Text = _t.StartMenu;
                _chkDesktop.Text = _t.Desktop;
                _chkStartup.Text = _t.Startup;
                _chkLaunch.Text = _t.Launch;
                _btnInstall.Text = _t.Install;
            }

            private void OnBrowseClick(object sender, EventArgs e)
            {
                using (var dlg = new FolderBrowserDialog())
                {
                    dlg.Description = _t.BrowseDesc;
                    dlg.SelectedPath = _installDir;
                    if (dlg.ShowDialog(this) == DialogResult.OK && !string.IsNullOrWhiteSpace(dlg.SelectedPath))
                    {
                        string chosen = dlg.SelectedPath.TrimEnd('\\');
                        if (!chosen.EndsWith(FolderName, StringComparison.OrdinalIgnoreCase))
                        {
                            chosen = Path.Combine(chosen, FolderName);
                        }
                        _installDir = chosen;
                        _lblPath.Text = _t.InstallTo + _installDir;
                    }
                }
            }

            private void OnInstallClick(object sender, EventArgs e)
            {
                _btnInstall.Enabled = false;
                _btnInstall.BackColor = Color.FromArgb(226, 232, 240);
                _btnInstall.Text = _t.Installing;
                Application.DoEvents();
                try
                {
                    KillRunningApp();
                    Directory.CreateDirectory(_installDir);

                    string exeDest = Path.Combine(_installDir, "Numpad2Arrow.exe");
                    string icoDest = Path.Combine(_installDir, "logo.ico");
                    string uninstDest = Path.Combine(_installDir, "Uninstall.exe");

                    ExtractResource("Numpad2Arrow.exe", exeDest);
                    ExtractResource("logo.ico", icoDest);
                    TryDeleteFile(Path.Combine(_installDir, "enable_numpad_arrows.reg"));
                    TryDeleteFile(Path.Combine(_installDir, "restore_default.reg"));
                    TryRemoveLegacyScancodeMap();

                    File.Copy(Process.GetCurrentProcess().MainModule.FileName, uninstDest, true);

                    if (_chkStartMenu.Checked)
                    {
                        string smDir = Path.Combine(
                            Environment.GetFolderPath(Environment.SpecialFolder.CommonPrograms), FolderName);
                        Directory.CreateDirectory(smDir);
                        TryDeleteFile(Path.Combine(smDir, "numpad2arrow.lnk"));
                        TryDeleteFile(Path.Combine(smDir, "Uninstall numpad2arrow.lnk"));
                        CreateShortcut(Path.Combine(smDir, AppName + ".lnk"), exeDest, icoDest, _installDir);
                        CreateShortcut(Path.Combine(smDir, "Uninstall " + AppName + ".lnk"), uninstDest, icoDest, _installDir, "/uninstall");
                    }

                    if (_chkDesktop.Checked)
                    {
                        TryDeleteFile(Path.Combine(
                            Environment.GetFolderPath(Environment.SpecialFolder.CommonDesktopDirectory), "numpad2arrow.lnk"));
                        string deskLnk = Path.Combine(
                            Environment.GetFolderPath(Environment.SpecialFolder.CommonDesktopDirectory), AppName + ".lnk");
                        CreateShortcut(deskLnk, exeDest, icoDest, _installDir);
                    }

                    if (_chkStartup.Checked)
                    {
                        CreateStartupTask(exeDest);
                    }

                    using (var key = Registry.LocalMachine.CreateSubKey(UninstallRegPath))
                    {
                        key.SetValue("DisplayName", AppName);
                        key.SetValue("DisplayVersion", AppVersion);
                        key.SetValue("Publisher", "Huy Vu");
                        key.SetValue("DisplayIcon", icoDest);
                        key.SetValue("InstallLocation", _installDir);
                        key.SetValue("UninstallString", "\"" + uninstDest + "\" /uninstall");
                        key.SetValue("NoModify", 1, RegistryValueKind.DWord);
                        key.SetValue("NoRepair", 1, RegistryValueKind.DWord);
                    }

                    Hide();
                    if (_chkLaunch.Checked)
                    {
                        Process.Start(new ProcessStartInfo(exeDest, "--show-panel") { WorkingDirectory = _installDir });
                    }
                    Close();
                }
                catch (Exception ex)
                {
                    MessageBox.Show(_t.Fail + ex.Message, AppName, MessageBoxButtons.OK, MessageBoxIcon.Error);
                    _btnInstall.Enabled = true;
                    _btnInstall.BackColor = Color.FromArgb(22, 24, 29);
                    _btnInstall.Text = _t.Install;
                }
            }

            private static void ExtractResource(string name, string destPath)
            {
                using (Stream s = Assembly.GetExecutingAssembly().GetManifestResourceStream(name))
                {
                    if (s == null) throw new FileNotFoundException("Missing embedded resource: " + name);
                    using (var fs = new FileStream(destPath, FileMode.Create, FileAccess.Write))
                        s.CopyTo(fs);
                }
            }

            private static void CreateShortcut(string lnkPath, string target, string iconPath, string workDir, string args = "")
            {
                Type shellType = Type.GetTypeFromProgID("WScript.Shell");
                object shell = Activator.CreateInstance(shellType);
                object shortcut = shellType.InvokeMember("CreateShortcut",
                    BindingFlags.InvokeMethod, null, shell, new object[] { lnkPath });
                Type scType = shortcut.GetType();
                scType.InvokeMember("TargetPath", BindingFlags.SetProperty, null, shortcut, new object[] { target });
                scType.InvokeMember("IconLocation", BindingFlags.SetProperty, null, shortcut, new object[] { iconPath });
                scType.InvokeMember("WorkingDirectory", BindingFlags.SetProperty, null, shortcut, new object[] { workDir });
                if (!string.IsNullOrEmpty(args))
                    scType.InvokeMember("Arguments", BindingFlags.SetProperty, null, shortcut, new object[] { args });
                scType.InvokeMember("Save", BindingFlags.InvokeMethod, null, shortcut, null);
            }
        }
    }
}
