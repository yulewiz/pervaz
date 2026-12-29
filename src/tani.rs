// Fitil'in tanıdığı uygulamalar: simgenin kimliğinden, adından ya da program dosyasından hangi çeşit olduğu bulunur.
// Liste bir bilgisayara göre değil, dünyada yaygın kullanılan programlara göre tutulur.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cesit { Klasor, Sohbet, Muzik, Oyun, Tarayici, Zeka, Mesaj, Kod, Film, Yazi, Foto, Toplanti, Posta, Tablo, Cizim, Kurgu, Kati, Guvenlik, Indirme, Uzak, Magaza, Ayar, Sosyal, Okuma, Arsiv }
use Cesit::*;

struct Grup {
    cesit: Cesit,
    /// Program dosyasının adı (uzantısız), birebir tutmalı
    dosya: &'static str,
    /// Ad içinde bütün sözcük olarak geçmeli; baştaki "=" adın tamamı bu olmalı demektir
    ad: &'static str,
    /// Mağaza uygulamalarının kimliği bununla başlar
    paket: &'static str,
}
/// Sıra önemlidir, adda ilk tutan kazanır: "YouTube Music" filmden, "Cloudflare WARP" koddan, "Amazon Kindle" mağazadan önce bakılır.
const GRUPLAR: [Grup; 25] = [
    Grup { cesit: Zeka,
        dosya: "claude|chatgpt|codex|copilot|gemini|perplexity|lm studio|ollama|ollama app|grok|deepseek|jan|msty|gpt4all|anythingllm|cherry studio|poe|doubao|kimi|manus",
        ad: "claude|chatgpt|codex|copilot|gemini|perplexity|lm studio|ollama|grok|deepseek|gpt4all|anythingllm|cherry studio|meta ai|mistral|le chat|=poe|character.ai|notebooklm|midjourney|qwen|kimi|manus|comfyui|=jan|=msty",
        paket: "claude_|anthropic|openai.|microsoft.copilot|microsoft.windows.ai.copilot" },
    Grup { cesit: Muzik,
        dosya: "spotify|itunes|applemusic|tidal|deezer|fizy|foobar2000|winamp|aimp|musicbee|amazon music|soundcloud|youtube music|qobuz|fl64|ableton live|audacity|reaper|mediamonkey|clementine|strawberry|plexamp|mixxx|rekordbox|virtualdj|napster",
        ad: "spotify|youtube music|youtube müzik|apple music|itunes|tidal|deezer|fizy|muud|amazon music|soundcloud|winamp|foobar2000|aimp|musicbee|mediamonkey|qobuz|pandora|napster|anghami|bandcamp|plexamp|shazam|tunein|audacity|fl studio|ableton live|cubase|pro tools|logic pro|garageband|reaper|virtualdj|rekordbox|serato|ses kaydedici|sound recorder|voice recorder|=music|=müzik",
        paket: "spotifyab.spotifymusic|appleinc.applemusic|appleinc.itunes|deezer.|wimpmusic.tidal|amazonmobilellc.amazonmusic|audacity" },
    Grup { cesit: Sohbet,
        dosya: "discord|discordcanary|discordptb|vesktop|teamspeak|ts3client_win64|ts3client_win32|mumble|ventrilo|guilded|revolt",
        ad: "discord|teamspeak|teamspeak 3|guilded|mumble|ventrilo",
        paket: "com.squirrel.discord" },
    Grup { cesit: Toplanti,
        dosya: "zoom|ms-teams|teams|webex|ciscocollabhost|lync|gotomeeting|jitsi meet|loom",
        ad: "zoom|zoom workplace|microsoft teams|google meet|webex|gotomeeting|jitsi meet|skype for business|facetime|=loom|=teams",
        paket: "msteams|microsoftteams" },
    Grup { cesit: Tarayici,
        dosya: "chrome|msedge|firefox|brave|opera|opera_gx|vivaldi|arc|zen|browser|librewolf|waterfox|tor|thorium|chromium|floorp|duckduckgo|iexplore|comet|dia|whale|maxthon|palemoon|seamonkey|slimjet|ucbrowser|qqbrowser|360se|360chrome|avastbrowser|avgbrowser|wavebox",
        ad: "google chrome|chrome beta|chrome dev|chrome canary|microsoft edge|firefox|brave|opera|opera gx|vivaldi|yandex browser|=yandex|tor browser|duckduckgo|chromium|safari|librewolf|waterfox|pale moon|floorp|zen browser|naver whale|maxthon|uc browser|avast secure browser|avg secure browser|perplexity comet|internet explorer|=arc|=dia|=zen|=comet",
        paket: "mozilla.firefox|msedge|thebrowsercompany.arc|duckduckgo.|operasoftware.|microsoft.microsoftedge" },
    Grup { cesit: Oyun,
        dosya: "steam|steamwebhelper|epicgameslauncher|riotclientservices|riotclientux|leagueclient|leagueclientux|league of legends|battle.net|battle.net launcher|eadesktop|ealauncher|origin|ubisoftconnect|upc|galaxyclient|xboxpcapp|minecraftlauncher|minecraft|robloxplayerbeta|robloxplayerlauncher|rockstarservice|playnite.desktopapp|playnite.fullscreenapp|geforcenow|valorant|valorant-win64-shipping|fivem|itch|gameloop|hd-player|dnplayer|nox|osu!|wargamingerrormonitor|wgc|heroic|curseforge|prismlauncher|tlauncher|lunar client|overwolf|genshinimpact|cs2|dota2|fortniteclient-win64-shipping|tslgame|r5apex|rocketleague|gta5|wow|overwatch|amazon games|faceit|retroarch|pcsx2-qt|rpcs3|ryujinx|cemu|ppssppwindows64|dolphin",
        ad: "steam|epic games|riot client|league of legends|valorant|battle.net|ea app|=ea|ea sports|ubisoft connect|gog galaxy|xbox|minecraft|roblox|playstation|ps remote play|rockstar games|playnite|geforce now|fortnite|counter-strike|osu!|heroic games launcher|curseforge|prism launcher|tlauncher|lunar client|badlion client|modrinth|bluestacks|ldplayer|noxplayer|gameloop|amazon games|faceit|overwolf|genshin impact|honkai: star rail|zenless zone zero|wuthering waves|hoyoplay|world of warcraft|diablo|overwatch|hearthstone|call of duty|apex legends|pubg|dota 2|rocket league|grand theft auto|red dead redemption|the sims|solitaire|among us|fall guys|world of tanks|war thunder|warframe|path of exile|rust|elden ring|cyberpunk 2077|euro truck simulator|football manager|retroarch|pcsx2|rpcs3|ryujinx|ppsspp|cemu",
        paket: "microsoft.gamingapp|microsoft.minecraft|microsoft.4297127d64ec6|robloxcorporation.roblox|microsoft.solitairecollection|microsoft.microsoftsolitairecollection|microsoft.xboxapp" },
    Grup { cesit: Mesaj,
        dosya: "whatsapp|whatsapp.root|telegram|signal|messenger|slack|bip|wechat|weixin|line|viber|skype|threema|element|beeper|snapchat|kakaotalk|zalo|qq|wxwork|feishu|lark|dingtalk|mattermost|rocket.chat|phoneexperiencehost",
        ad: "whatsapp|telegram|signal|messenger|slack|bip|wechat|weixin|viber|skype|snapchat|kakaotalk|zalo|tencent qq|dingtalk|feishu|mattermost|rocket.chat|threema|beeper|google messages|google mesajlar|google chat|telefon bağlantısı|phone link|=line|=lark|=element|=messages|=mesajlar|=qq",
        paket: "5319275a.whatsapp|telegrammessengerllp|facebook.317180b0bb486|microsoft.skypeapp|slack|microsoft.yourphone" },
    Grup { cesit: Kurgu,
        dosya: "adobe premiere pro|afterfx|resolve|capcut|filmora|wondershare filmora|obs64|obs32|streamlabs desktop|streamlabs obs|shotcut|kdenlive|openshot-qt|handbrake|camtasia|camtasiastudio|clipchamp",
        ad: "premiere|premiere pro|after effects|media encoder|davinci resolve|capcut|filmora|obs studio|streamlabs|clipchamp|shotcut|kdenlive|openshot|handbrake|camtasia|vegas pro|final cut pro|imovie|tiktok live studio|=obs",
        paket: "clipchamp." },
    Grup { cesit: Sosyal,
        dosya: "instagram|tiktok|facebook|twitter|threads|pinterest",
        ad: "instagram|tiktok|facebook|twitter|reddit|pinterest|linkedin|tumblr|bluesky|mastodon|=threads|=x|weibo|quora|9gag|ekşi sözlük",
        paket: "facebook.instagram|facebook.facebook|bytedancepte.ltd.tiktok|9e2f88e3.twitter|7ee7776c.linkedinforwindows" },
    Grup { cesit: Film,
        dosya: "vlc|netflix|mpc-hc64|mpc-hc|mpc-be64|potplayermini64|potplayermini|kmplayer64|mpv|mpvnet|smplayer|plex|stremio|kodi|primevideo|disneyplus|exxen|blutv|video.ui|microsoft.media.player|wmplayer|twitch|jellyfinmediaplayer|bilibili",
        ad: "vlc|netflix|youtube|prime video|disney+|exxen|blutv|gain|=tod|tabii|puhutv|bein connect|mubi|hbo max|hulu|paramount+|peacock|crunchyroll|apple tv|twitch|=kick|plex|stremio|kodi|jellyfin|emby|media player|medya oynatıcı|windows media player|potplayer|kmplayer|gom player|smplayer|mpv|mpc-hc|media player classic|quicktime player|iina|bilibili|vimeo|dailymotion|rakuten viki|filmler ve tv|movies & tv|=tv",
        paket: "4df9e0f8.netflix|amazonvideo.primevideo|disney.37853fc22b2ce|videolan.vlc|microsoft.zunevideo|microsoft.zunemusic|microsoft.media.player|appleinc.appletvwin" },
    Grup { cesit: Okuma,
        dosya: "acrobat|acrord32|foxitpdfreader|foxitreader|foxitpdfeditor|sumatrapdf|pdfxedit|calibre|calibre-parallel|ebook-viewer|kindle|zotero|mendeley reference manager|okular|anki|duolingo|xodo",
        ad: "acrobat|acrobat reader|adobe reader|foxit|sumatrapdf|pdf-xchange editor|pdf24|pdfelement|okular|calibre|kindle|e-book viewer|audible|google play books|google play kitaplar|zotero|mendeley|=anki|duolingo|khan academy|wikipedia|vikipedi|=books|=kitaplar|=kitap|=preview",
        paket: "adobe.acrobat|amzn.kindle|duolingo" },
    Grup { cesit: Guvenlik,
        dosya: "malwarebytes|mbam|avastui|avgui|avira|egui|avpui|1password|bitwarden|keepass|keepassxc|lastpass|dashlane|nordvpn|nordpass|protonvpn|protonvpn.client|surfshark|openvpn-gui|openvpnconnect|tailscale-ipn|wireguard|cloudflare warp|windscribe|mullvad vpn|securityhealthhost",
        ad: "windows güvenliği|windows security|defender|malwarebytes|avast|avg|avira|eset|kaspersky|bitdefender|norton|mcafee|trend micro|1password|bitwarden|keepass|keepassxc|lastpass|dashlane|nordpass|proton pass|authy|authenticator|vpn|nordvpn|expressvpn|protonvpn|surfshark|openvpn|openvpn connect|wireguard|tailscale|cloudflare warp|windscribe|cyberghost|globalprotect|forticlient|cisco anyconnect|cisco secure client|ivanti secure access client|pulse secure|zscaler|=passwords|=parolalar",
        paket: "microsoft.sechealthui|agilebits.1password|bitwarden" },
    Grup { cesit: Uzak,
        dosya: "teamviewer|anydesk|rustdesk|parsecd|mstsc|msrdc|msrdcw|vncviewer|moonlight|splashtop",
        ad: "teamviewer|anydesk|rustdesk|parsec|uzak masaüstü|uzak masaüstü bağlantısı|remote desktop|uzaktan masaüstü|vnc viewer|realvnc|tightvnc|ultravnc|moonlight|splashtop|hızlı yardım|quick assist|=windows app",
        paket: "microsoft.remotedesktop|microsoftcorporationii.windows365|microsoftcorporationii.quickassist" },
    Grup { cesit: Posta,
        dosya: "outlook|olk|hxoutlook|hxcalendarappimm|thunderbird|mailspring|mailclient|foxmail|notion calendar|proton mail",
        ad: "outlook|gmail|thunderbird|proton mail|yahoo mail|em client|mailspring|foxmail|posta ve takvim|mail and calendar|google calendar|google takvim|notion calendar|=mail|=posta|=takvim|=calendar|=spark|spark mail",
        paket: "microsoft.outlookforwindows|microsoft.windowscommunicationsapps|microsoft.office.outlook" },
    Grup { cesit: Tablo,
        dosya: "excel|msaccess|winproj|calculatorapp|calculator|calc|win32calc|scalc|pbidesktop|tableau|tradingview|binance",
        ad: "excel|google sheets|google e-tablolar|hesap makinesi|calculator|libreoffice calc|power bi|power bi desktop|tableau|spss|tradingview|metatrader|metatrader 4|metatrader 5|binance|=numbers|matriks|=access|microsoft access|=project|microsoft project",
        paket: "microsoft.windowscalculator|microsoft.office.excel|microsoft.microsoftpowerbidesktop" },
    Grup { cesit: Foto,
        dosya: "windowscamera|photos|snippingtool|screenclippinghost|sharex|greenshot|lightshot|i_view64|i_view32|xnview|xnviewmp|fsviewer|imageglass|nomacs|lightroom|picasa3",
        ad: "kamera|camera|fotoğraflar|photos|ekran alıntısı aracı|snipping tool|sharex|greenshot|lightshot|irfanview|xnview|xnview mp|faststone|imageglass|lightroom|photo booth|shottr",
        paket: "microsoft.windowscamera|microsoft.windows.photos|microsoft.screensketch" },
    Grup { cesit: Cizim,
        dosya: "photoshop|visio|illustrator|indesign|mspaint|paintdotnet|gimp|gimp-3|gimp-3.0|gimp-2.10|krita|figma|canva|inkscape|affinity|coreldrw|clipstudiopaint|sai|sai2|aseprite|medibangpaintpro|firealpaca|draw.io|miro|microsoftwhiteboard",
        ad: "photoshop|illustrator|indesign|paint|paint.net|gimp|krita|figma|canva|inkscape|affinity|coreldraw|clip studio paint|aseprite|medibang|sketchbook|procreate|draw.io|libreoffice draw|whiteboard|miro|adobe express|adobe fresco|excalidraw|visio|=sketch|=freeform",
        paket: "microsoft.paint|microsoft.mspaint|microsoft.whiteboard|canva." },
    Grup { cesit: Kati,
        dosya: "blender|blender-launcher|acad|fusion360|sketchup|sldworks|revit|3dsmax|cinema 4d|zbrush|rhino|freecad|ultimaker-cura|bambu-studio|prusa-slicer|orca-slicer",
        ad: "blender|autocad|fusion 360|autodesk fusion|sketchup|solidworks|revit|3ds max|autodesk maya|cinema 4d|zbrush|rhino|freecad|ultimaker cura|bambu studio|prusaslicer|orcaslicer|lumion|3d viewer|3b görüntüleyici|solid edge|openscad",
        paket: "microsoft.microsoft3dviewer" },
    Grup { cesit: Kod,
        dosya: "code|code - insiders|cursor|windsurf|devenv|rider64|idea64|pycharm64|webstorm64|clion64|goland64|phpstorm64|rubymine64|datagrip64|rustrover64|studio64|sublime_text|zed|vscodium|windowsterminal|wt|powershell|pwsh|cmd|powershell_ise|eclipse|githubdesktop|gitkraken|sourcetree|fork|postman|insomnia|bruno|docker desktop|unity|unity hub|unrealeditor|godot|alacritty|warp|wezterm-gui|antigravity|kiro|trae|saplogon|putty|mobaxterm|termius|dbeaver|ssms|azuredatastudio|heidisql|mysqlworkbench|pgadmin4|mongodbcompass|arduino ide|matlab|rstudio|wireshark|git-bash",
        ad: "visual studio code|visual studio|vscodium|cursor|windsurf|antigravity|=kiro|=trae|=zed|terminal|iterm|iterm2|ghostty|alacritty|wezterm|=warp|=kitty|powershell|komut istemi|command prompt|android studio|intellij idea|pycharm|webstorm|clion|goland|phpstorm|rubymine|datagrip|rustrover|rider|sublime text|xcode|eclipse|netbeans|github|github desktop|gitkraken|sourcetree|git bash|git gui|unity|unity hub|unreal engine|godot|docker|docker desktop|postman|insomnia|=bruno|putty|mobaxterm|termius|winscp|dbeaver|sql server management studio|mysql workbench|pgadmin|mongodb compass|heidisql|arduino ide|matlab|rstudio|jupyter|jupyterlab|python|idle|node.js|git cmd|anaconda navigator|wireshark|ubuntu|wsl|sap logon",
        paket: "microsoft.windowsterminal|microsoft.visualstudiocode|microsoft.powershell|canonicalgrouplimited.ubuntu|pythonsoftwarefoundation." },
    Grup { cesit: Indirme,
        dosya: "qbittorrent|utorrent|bittorrent|transmission-qt|deluge|idman|fdm|jdownloader2|filezilla|cyberduck|onedrive|dropbox|googledrivefs|megasync|localsend",
        ad: "qbittorrent|utorrent|µtorrent|bittorrent|transmission|deluge|internet download manager|free download manager|jdownloader|jdownloader 2|filezilla|cyberduck|onedrive|dropbox|google drive|icloud|icloud drive|megasync|=mega|pcloud|yandex disk|=box|localsend|wetransfer",
        paket: "microsoft.onedrivesync|microsoft.microsoftskydrive|appleinc.icloud" },
    Grup { cesit: Magaza,
        dosya: "winstore.app",
        ad: "microsoft store|app store|google play|play store|amazon|trendyol|hepsiburada|aliexpress|ebay|temu|shein|etsy|=n11|yemeksepeti|sahibinden",
        paket: "microsoft.windowsstore|amazon.com.amazon" },
    Grup { cesit: Yazi,
        dosya: "winword|notepad|notepad++|obsidian|notion|onenote|evernote|wordpad|typora|soffice|swriter|simpress|logseq|wps|desktopeditors|microsoft.notes|scrivener|anytype|craft|joplin|simplenote|powerpnt|todoist|ticktick|trello|asana|clickup|grammarly desktop",
        ad: "word|not defteri|notepad|notepad++|obsidian|notion|onenote|evernote|typora|libreoffice|openoffice|onlyoffice|wps office|yapışkan notlar|sticky notes|powerpoint|keynote|google docs|google dokümanlar|google slides|google slaytlar|google keep|joplin|logseq|simplenote|anytype|scrivener|grammarly|todoist|ticktick|trello|asana|clickup|jira|microsoft to do|=pages|=notes|=notlar|=reminders|=hatırlatıcılar|=anımsatıcılar",
        paket: "microsoft.windowsnotepad|microsoft.office.winword|microsoft.office.onenote|microsoft.office.powerpnt|microsoft.microsoftstickynotes|microsoft.todos|notion.id|md.obsidian|obsidian" },
    Grup { cesit: Arsiv,
        dosya: "winrar|7zfm|7zg|bandizip|peazip|winzip64|winzip32|nanazip.modern.filemanager|haozip|izarc|powerarchiver|universalextractor",
        ad: "winrar|7-zip|7-zip file manager|bandizip|peazip|nanazip|winzip|the unarchiver|izarc|powerarchiver|haozip|=keka|=betterzip|=arşiv yöneticisi|=archive utility",
        paket: "40174mouridi.nanazip|winzipcomputing.winzip|bandisoft" },
    Grup { cesit: Klasor,
        dosya: "explorer|totalcmd64|totalcmd|files|doublecmd|xyplorer|freecommander|dopus|onecommander",
        ad: "dosya gezgini|file explorer|total commander|double commander|directory opus|onecommander|xyplorer|freecommander|=finder|=files|=bu bilgisayar|=this pc",
        paket: "microsoft.windows.explorer|files_1y0xx7n9077q4|49306atecsolution.files" },
    Grup { cesit: Ayar,
        dosya: "systemsettings|taskmgr|control|regedit|mmc|ccleaner|ccleaner64|powertoys|powertoys.settings|revounin|revouninpro|windirstat|wiztree64|treesizefree|cpuz_x64|cpuz|gpu-z|hwinfo64|hwmonitor|msiafterburner|nvidia app|lghub|icue|steelseriesgg|armourycrate|everything|virtualbox|vmware|rufus|crystaldiskinfo64|crystaldiskmark64",
        ad: "=ayarlar|=settings|sistem ayarları|system settings|system preferences|denetim masası|control panel|görev yöneticisi|task manager|aygıt yöneticisi|device manager|kayıt defteri düzenleyicisi|registry editor|disk temizleme|disk cleanup|ccleaner|powertoys|revo uninstaller|windirstat|treesize|wiztree|cpu-z|gpu-z|hwinfo|hwmonitor|msi afterburner|msi center|nvidia app|geforce experience|amd software|logitech g hub|logi options+|razer synapse|icue|steelseries gg|armoury crate|lenovo vantage|myasus|mydell|hp support assistant|virtualbox|vmware workstation|balenaetcher|aida64|rivatuner|windows araçları|windows tools|bilgisayar yönetimi|computer management|sistem bilgisi|system information|görev zamanlayıcı|task scheduler|=hizmetler|=services|rufus|crystaldiskinfo|activity monitor|etkinlik monitörü|disk utility|disk izlencesi",
        paket: "windows.immersivecontrolpanel|microsoft.windows.controlpanel|microsoft.powertoys|nvidiacorp.nvidiacontrolpanel|advancedmicrodevicesinc" },
];
/// Oyunların kurulduğu klasörler
const OYUN_YERI: [&str; 9] = ["\\steamapps\\common\\", "\\riot games\\", "\\epic games\\", "\\xboxgames\\", "\\ea games\\", "\\gog games\\", "\\gog galaxy\\games\\", "\\ubisoft game launcher\\games\\", "\\battle.net\\"];

/// Program bir oyunun kurulduğu yerde mi?
pub fn oyun_yeri(yol: &str) -> bool { let y = yol.to_lowercase(); OYUN_YERI.iter().any(|k| y.contains(k)) }
/// Program oyunun kendisi mi? Steam gibi oyun açtıranlar sayılmaz.
pub fn oyun(yol: &str) -> bool {
    const ACAN: &str = "|steam|steamwebhelper|epicgameslauncher|riotclientservices|riotclientux|battle.net|battle.net launcher|eadesktop|ealauncher|origin|ubisoftconnect|upc|galaxyclient|xboxpcapp|minecraftlauncher|robloxplayerlauncher|playnite.desktopapp|geforcenow|itch|heroic|curseforge|prismlauncher|overwolf|amazon games|faceit|";
    let y = yol.to_lowercase();
    let d = y.rsplit('\\').next().and_then(|d| d.strip_suffix(".exe")).unwrap_or("");
    oyun_yeri(yol) || (!ACAN.contains(&format!("|{d}|")) && GRUPLAR.iter().any(|g| g.cesit == Oyun && g.dosya.split('|').any(|a| a == d)))
}
fn sozcuk(ad: &str, ara: &str) -> bool {
    if let Some(tam) = ara.strip_prefix('=') { return ad == tam; }
    ad.match_indices(ara).any(|(i, _)| !ad[..i].chars().next_back().is_some_and(char::is_alphanumeric) && !ad[i + ara.len()..].chars().next().is_some_and(char::is_alphanumeric))
}
fn bul(alan: fn(&Grup) -> &'static str, tut: impl Fn(&str) -> bool) -> Option<Cesit> {
    GRUPLAR.iter().find(|g| alan(g).split('|').any(|a| !a.is_empty() && tut(a))).map(|g| g.cesit)
}
/// `yol`: simgenin gösterdiği program dosyası, biliniyorsa
pub fn tani(kimlik: &str, ad: &str, yol: Option<&str>) -> Option<Cesit> {
    let (kimlik, ad) = (kimlik.to_lowercase(), ad.to_lowercase());
    // siteden yapılan uygulamanın dosyası tarayıcınındır, onu adı söyler
    let site = ["._crx_", "chrome_proxy", "msedge_proxy"].iter().any(|s| kimlik.contains(s) || yol.is_some_and(|y| y.contains(s)));
    let adla = || bul(|g| g.ad, |a| sozcuk(&ad, a));
    if site { return adla(); }
    // duvar kâğıdı Steam'den gelir ama oyun değildir
    if sozcuk(&ad, "wallpaper engine") { return None; }
    // Steam'den kurulan program da olabilir (Blender, OBS): adı tanınmıyorsa oyundur
    if kimlik.starts_with("steam://rungameid") || kimlik.starts_with("com.epicgames.launcher://apps") { return adla().or(Some(Oyun)); }
    if let Some(c) = bul(|g| g.paket, |p| kimlik.starts_with(p)) { return Some(c); }
    let dosya = |y: &str| { let y = y.to_lowercase(); y.rsplit(['\\', '/']).next().and_then(|d| d.strip_suffix(".exe")).map(str::to_string) };
    for y in [yol, Some(kimlik.as_str())].into_iter().flatten() {
        if let Some(d) = dosya(y) && let Some(c) = bul(|g| g.dosya, |a| a == d) { return Some(c); }
        if oyun_yeri(y) { return adla().or(Some(Oyun)); }
    }
    adla()
}

#[test]
fn oyunun_kendisi() {
    assert!(oyun(r"D:\Oyunlar\osu!\osu!.exe") && oyun(r"D:\SteamLibrary\steamapps\common\X\x.exe"));
    assert!(!oyun(r"C:\Program Files (x86)\Steam\steam.exe") && !oyun(r"C:\a\chrome.exe") && !oyun(""));
}
#[test]
fn uygulamalari_tanir() {
    let t = |k: &str, a: &str| tani(k, a, None);
    // çubukta duran kimlikler
    assert_eq!(t("Microsoft.Windows.Explorer", "Dosya Gezgini"), Some(Klasor));
    assert_eq!(t("Chrome", "Google Chrome"), Some(Tarayici));
    assert_eq!(t("Claude_pzs8sxrjxfjjc!Claude", "Claude"), Some(Zeka));
    assert_eq!(t("OpenAI.Codex_2p2nqsd0c76g0!App", "Codex"), Some(Zeka));
    assert_eq!(t("com.squirrel.Discord.Discord", "Discord"), Some(Sohbet));
    assert_eq!(t("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify", "Spotify"), Some(Muzik));
    assert_eq!(t("{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}\\Steam\\steam.exe", "Steam"), Some(Oyun));
    assert_eq!(t("md.obsidian", "Obsidian"), Some(Yazi));
    // yalnız adından ya da dosyasından
    assert_eq!(t("Microsoft.AutoGenerated.{7288B581-0000}", "League of Legends"), Some(Oyun));
    assert_eq!(t("Microsoft.AutoGenerated.{0-0}", "Visual Studio Code"), Some(Kod));
    assert_eq!(t("Valve.Steam.Client", "Steam"), Some(Oyun));
    assert_eq!(t("C:\\Program Files (x86)\\Steam\\steam.exe", "Steam"), Some(Oyun));
    assert_eq!(t("steam://rungameid/1", "Bir Oyun"), Some(Oyun));
    assert_eq!(t("steam://rungameid/365670", "Blender"), Some(Kati));
    assert_eq!(t("steam://rungameid/431960", "Wallpaper Engine"), None);
    assert_eq!(t("Microsoft.WindowsCamera_8wekyb3d8bbwe!App", "Kamera"), Some(Foto));
    assert_eq!(tani("x", "Oyunum", Some("d:\\steamapps\\common\\oyun\\oyun.exe")), Some(Oyun));
    assert_eq!(tani("x", "VLC media player", Some("c:\\program files\\videolan\\vlc\\vlc.exe")), Some(Film));
    assert_eq!(tani("MSEdge", "Microsoft Edge", Some("c:\\program files (x86)\\microsoft\\edge\\application\\msedge.exe")), Some(Tarayici));
    // siteden yapılmış uygulama tarayıcı sayılmaz
    assert_eq!(tani("Chrome._crx_abc", "YouTube Music", Some("c:\\program files\\google\\chrome\\application\\chrome_proxy.exe")), Some(Muzik));
    assert_eq!(tani("Chrome._crx_abd", "YouTube", None), Some(Film));
    assert_eq!(tani("Chrome._crx_abe", "Yemek Tarifleri", None), None);
    // sözcüğün içinde geçen ad sayılmaz, bilinmeyen uygulama bilinmez
    assert_eq!(t("x", "WordPress Yöneticisi"), None);
    assert_eq!(t("x", "Boxer"), None);
}

/// Dünyada yaygın programlar, Başlat menüsünde ya da Mac'te göründükleri adla
#[test]
fn yaygin_programlari_tanir() {
    let hepsi: [(Cesit, &str); 25] = [
        (Zeka, "ChatGPT|Claude|Microsoft Copilot|Perplexity|LM Studio|Ollama|DeepSeek"),
        (Muzik, "Apple Music|YouTube Music|Amazon Music|Deezer|TIDAL|SoundCloud|iTunes|AIMP|foobar2000|MusicBee|Audacity|FL Studio|Müzik"),
        (Sohbet, "Discord|TeamSpeak 3 Client"),
        (Toplanti, "Zoom|Zoom Workplace|Microsoft Teams|Google Meet|Webex"),
        (Tarayici, "Firefox|Brave|Opera GX Browser|Vivaldi|Safari|Arc|Yandex|Tor Browser|Avast Secure Browser"),
        (Oyun, "Epic Games Launcher|Battle.net|Ubisoft Connect|GOG GALAXY|EA|Xbox|Minecraft Launcher|Roblox Player|Genshin Impact|Counter-Strike 2|BlueStacks 5|Solitaire & Casual Games"),
        (Mesaj, "WhatsApp|Telegram Desktop|Signal|Messenger|Slack|LINE|Viber|KakaoTalk|Telefon Bağlantısı"),
        (Sosyal, "Instagram|TikTok|Facebook|X|Reddit|Pinterest|LinkedIn"),
        (Kurgu, "Adobe Premiere Pro 2026|Adobe After Effects 2026|DaVinci Resolve|CapCut|OBS Studio|HandBrake|Shotcut|Microsoft Clipchamp|TikTok LIVE Studio"),
        (Film, "Netflix|Prime Video|Amazon Prime Video|Disney+|Medya Oynatıcı|VLC media player|Plex|IINA|Twitch|Tabii"),
        (Arsiv, "WinRAR|7-Zip File Manager|Bandizip|PeaZip|NanaZip|WinZip"),
        (Okuma, "Adobe Acrobat|Foxit PDF Reader|SumatraPDF|calibre - E-book management|Amazon Kindle|Duolingo"),
        (Guvenlik, "Windows Güvenliği|Malwarebytes|Avast Free Antivirus|1Password|Bitwarden|KeePassXC|NordVPN|Proton VPN|Cloudflare WARP|Tailscale|FortiClient VPN|Cisco Secure Client"),
        (Uzak, "AnyDesk|TeamViewer|RustDesk|Uzak Masaüstü Bağlantısı|Chrome Remote Desktop|Parsec"),
        (Posta, "Outlook|Outlook (classic)|Gmail|Thunderbird|Google Calendar|Takvim|Mail"),
        (Tablo, "Excel|Google Sheets|Hesap Makinesi|Calculator|Power BI Desktop|LibreOffice Calc|TradingView|MetaTrader 5|Access"),
        (Foto, "Kamera|Fotoğraflar|Ekran Alıntısı Aracı|Snipping Tool|ShareX|IrfanView 64 4.72|Adobe Lightroom"),
        (Cizim, "Adobe Photoshop 2026|Adobe Illustrator 2026|Paint|paint.net|GIMP 3.0.4|Krita|Figma|Canva|Inkscape|draw.io|CorelDRAW|Visio"),
        (Kati, "Blender 5.3|AutoCAD 2026|Autodesk Fusion|SketchUp 2026|SOLIDWORKS 2026|Bambu Studio|UltiMaker Cura 5.11|FreeCAD"),
        (Kod, "Visual Studio Code|Visual Studio 2026|Cursor|Docker Desktop|GitHub Desktop|Terminal|iTerm|Ghostty|Android Studio|IntelliJ IDEA Community Edition|Postman|DBeaver|PuTTY|Wireshark|Unity Hub|Xcode"),
        (Indirme, "qBittorrent|µTorrent|FileZilla|Dropbox|OneDrive|Google Drive|Internet Download Manager|iCloud|Transmission"),
        (Magaza, "Microsoft Store|App Store|Amazon|Trendyol|Hepsiburada|eBay"),
        (Yazi, "Word|PowerPoint|OneNote|Notion|Not Defteri|Notepad++|LibreOffice Writer|LibreOffice|Google Docs|Evernote|Obsidian|Trello|Notes"),
        (Klasor, "Dosya Gezgini|Finder|Total Commander|Directory Opus"),
        (Ayar, "Ayarlar|Görev Yöneticisi|Denetim Masası|CCleaner|PowerToys|MSI Afterburner|NVIDIA App|CPU-Z|System Settings"),
    ];
    let yanlis: Vec<_> = hepsi.iter().flat_map(|(c, l)| l.split('|').map(move |a| (*c, a, tani("x", a, None)))).filter(|(c, _, s)| *s != Some(*c)).collect();
    assert!(yanlis.is_empty(), "{yanlis:?}");
    // aynı dosya, ad ya da paket iki grupta birden yazılmış olmamalı; her çeşit bir kez geçer
    for alan in [(|g| g.dosya) as fn(&Grup) -> &'static str, |g| g.ad, |g| g.paket] {
        let mut l: Vec<&str> = GRUPLAR.iter().flat_map(|g| alan(g).split('|')).filter(|x| !x.is_empty()).collect();
        l.sort();
        let cift: Vec<_> = l.windows(2).filter(|w| w[0] == w[1]).map(|w| w[0]).collect();
        assert!(cift.is_empty(), "iki kez: {cift:?}");
        assert!(l.iter().all(|x| *x == x.trim() && *x == x.to_lowercase()));
    }
}
