; HomePod for Windows — Multi-Language Inno Setup Installer Script
; Supports: English, Spanish, French, German, Russian, Hindi, Simplified Chinese, Japanese

#ifndef AppVersion
  #define AppVersion "1.5.0"
#endif

#ifndef DistExePath
  #define DistExePath "..\dist\HomePodForWindows.exe"
#endif

[Setup]
AppId={{8F6C6C1B-9F1A-4D7E-A74F-3D7D0A7F1201}
AppName=HomePod for Windows
AppVersion={#AppVersion}
AppPublisher=HomePod for Windows Contributors
AppPublisherURL=https://ishanp8761.github.io/homepod-for-windows/
AppSupportURL=https://github.com/ishanp8761/homepod-for-windows/issues
AppUpdatesURL=https://github.com/ishanp8761/homepod-for-windows/releases
DefaultDirName={autopf}\HomePod for Windows
DefaultGroupName=HomePod for Windows
DisableProgramGroupPage=yes
LicenseFile=..\LICENSE
OutputDir=..\dist
OutputBaseFilename=HomePodForWindows-Setup-v{#AppVersion}-x86_64
Compression=lzma2/ultra64
SolidCompression=yes
LZMANumBlockThreads=auto
LZMAUseSeparateProcess=yes
UninstallDisplayIcon={app}\HomePodForWindows.exe
WizardStyle=modern
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesInstallIn64BitMode=x64compatible
ShowLanguageDialog=yes
UsePreviousLanguage=no

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "hi"; MessagesFile: "compiler:Default.isl,languages\Hindi.isl"
Name: "zhcn"; MessagesFile: "compiler:Default.isl,languages\ChineseSimplified.isl"
Name: "ja"; MessagesFile: "compiler:Languages\Japanese.isl"

[CustomMessages]
en.AppLangCode=en
es.AppLangCode=es
fr.AppLangCode=fr
de.AppLangCode=de
ru.AppLangCode=ru
hi.AppLangCode=hi
zhcn.AppLangCode=zh-CN
ja.AppLangCode=ja

en.LaunchApp=Launch HomePod for Windows
es.LaunchApp=Iniciar HomePod for Windows
fr.LaunchApp=Lancer HomePod for Windows
de.LaunchApp=HomePod for Windows starten
ru.LaunchApp=Запустить HomePod for Windows
hi.LaunchApp=HomePod for Windows शुरू करें
zhcn.LaunchApp=启动 HomePod for Windows
ja.LaunchApp=HomePod for Windows を起動する

en.DesktopShortcut=Create a &desktop shortcut
es.DesktopShortcut=Crear un acceso directo en el &escritorio
fr.DesktopShortcut=Créer un raccourci sur le &bureau
de.DesktopShortcut=&Desktopverknüpfung erstellen
ru.DesktopShortcut=Создать ярлык на &рабочем столе
hi.DesktopShortcut=&डेस्कटॉप शॉर्टकट बनाएँ
zhcn.DesktopShortcut=创建桌面快捷方式(&D)
ja.DesktopShortcut=デスクトップにショートカットを作成する(&D)

[Tasks]
Name: "desktopicon"; Description: "{cm:DesktopShortcut}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#DistExePath}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\docs\GETTING_STARTED.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\docs\FAQ.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\SECURITY.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\PRIVACY.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\TERMS.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\HomePod for Windows"; Filename: "{app}\HomePodForWindows.exe"; Parameters: "--lang {cm:AppLangCode}"
Name: "{autodesktop}\HomePod for Windows"; Filename: "{app}\HomePodForWindows.exe"; Parameters: "--lang {cm:AppLangCode}"; Tasks: desktopicon

[Run]
Filename: "netsh.exe"; Parameters: "advfirewall firewall add rule name=""HomePod for Windows (Private AirPlay/RAOP UDP)"" dir=in action=allow program=""{app}\HomePodForWindows.exe"" protocol=UDP profile=private enable=yes"; Flags: runhidden waituntilterminated; Check: IsAdminInstallMode
Filename: "netsh.exe"; Parameters: "advfirewall firewall add rule name=""HomePod for Windows (Private mDNS UDP 5353)"" dir=in action=allow protocol=UDP localport=5353 profile=private enable=yes"; Flags: runhidden waituntilterminated; Check: IsAdminInstallMode
Filename: "{app}\HomePodForWindows.exe"; Parameters: "--lang {cm:AppLangCode}"; Description: "{cm:LaunchApp}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "netsh.exe"; Parameters: "advfirewall firewall delete rule name=""HomePod for Windows (Private AirPlay/RAOP UDP)"""; Flags: runhidden waituntilterminated; RunOnceId: "RemoveFirewallRule"; Check: IsAdminInstallMode
Filename: "netsh.exe"; Parameters: "advfirewall firewall delete rule name=""HomePod for Windows (Private mDNS UDP 5353)"""; Flags: runhidden waituntilterminated; RunOnceId: "RemoveMdnsFirewallRule"; Check: IsAdminInstallMode
; v1.5.0: ships with concise 20-language docs and automatic Private-profile mDNS rule.
