//! Integration test with a fake pacman script: verifies program listing,
//! AUR detection, protection, and uninstall preview without touching a
//! real system.

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

const FAKE_PACMAN: &str = r#"#!/bin/sh
case "$1" in
  -Qeq) printf "firefox\nlinux-cachyos\nmy-aur-tool\n" ;;
  -Qmq) printf "my-aur-tool\n" ;;
  -Qdtq) printf "old-lib\n" ;;
  -Qi)
    cat <<'EOF'
Name            : firefox
Version         : 128.0.3-1
Description     : Fast, Private & Safe Web Browser
Groups          : None
Required By     : None
Installed Size  : 254.31 MiB
Install Date    : Sat 28 Dec 2024 03:12:45 PM EET

Name            : linux-cachyos
Version         : 6.12.1-1
Description     : The Linux-cachyos kernel and modules
Groups          : None
Required By     : linux-cachyos-headers
Installed Size  : 182.50 MiB
Install Date    : Mon 01 Jan 2024 10:00:00 AM EET

Name            : my-aur-tool
Version         : 1.2.3-1
Description     : A tool from the AUR
Groups          : None
Required By     : None
Installed Size  : 10.00 MiB
Install Date    : Mon 01 Jan 2024 10:00:00 AM EET

Name            : old-lib
Version         : 0.9-1
Description     : Orphan library
Groups          : None
Required By     : None
Installed Size  : 5.00 MiB
Install Date    : Mon 01 Jan 2024 10:00:00 AM EET

Name            : gtk3
Version         : 3.24-1
Description     : Toolkit
Groups          : None
Required By     : firefox
Installed Size  : 50.00 MiB
Install Date    : Mon 01 Jan 2024 10:00:00 AM EET
EOF
    ;;
  -Qo)
    shift
    for f in "$@"; do
      case "$f" in
        */firefox) echo "$f is owned by firefox 128.0.3-1" ;;
        *) echo "error: No package owns $f" >&2 ;;
      esac
    done
    ;;
  -Rns)
    # preview mode only in tests: --print --print-format %n <pkg>
    for a in "$@"; do last="$a"; done
    echo "$last"
    if [ "$last" = "firefox" ]; then echo "gtk3"; fi
    ;;
  *) echo "fake pacman: unhandled $*" >&2; exit 1 ;;
esac
"#;

fn setup() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("arch-sweep-fake-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let bin = dir.join("bin");
    let home = dir.join("home");
    let apps = dir.join("applications");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(home.join(".cache")).unwrap();
    std::fs::create_dir_all(&apps).unwrap();

    let pacman = bin.join("pacman");
    std::fs::write(&pacman, FAKE_PACMAN).unwrap();
    std::fs::set_permissions(&pacman, std::fs::Permissions::from_mode(0o755)).unwrap();

    // A fake firefox executable + desktop file so owner matching runs.
    let firefox_bin = bin.join("firefox");
    std::fs::write(&firefox_bin, "#!/bin/sh\n").unwrap();
    std::fs::set_permissions(&firefox_bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(
        apps.join("firefox.desktop"),
        format!(
            "[Desktop Entry]\nType=Application\nName=Firefox\nIcon=firefox\nExec={} %u\n",
            firefox_bin.display()
        ),
    )
    .unwrap();

    std::env::set_var("ARCH_SWEEP_PACMAN", &pacman);
    std::env::set_var("ARCH_SWEEP_HOME", &home);
    std::env::set_var("ARCH_SWEEP_APPLICATIONS_DIR", &apps);
    // Make sure flatpak (absent in the VM) does not leak in from PATH.
    std::env::set_var("ARCH_SWEEP_FLATPAK", dir.join("no-flatpak"));
    dir
}

#[test]
fn fake_pacman_listing_and_preview() {
    let _guard = LOCK.lock().unwrap();
    let _dir = setup();

    let programs = arch_sweep_lib::packages::list_programs();
    let names: Vec<&str> = programs.iter().map(|p| p.name.as_str()).collect();
    assert!(names.contains(&"firefox"), "programs: {:?}", names);
    assert!(names.contains(&"linux-cachyos"));
    assert!(names.contains(&"my-aur-tool"));
    // Dependencies (gtk3) and orphans (old-lib) are not explicit programs.
    assert!(!names.contains(&"gtk3"));
    assert!(!names.contains(&"old-lib"));

    let firefox = programs.iter().find(|p| p.name == "firefox").unwrap();
    assert_eq!(firefox.source, "pacman");
    assert_eq!(firefox.display_name, "Firefox");
    assert!(!firefox.protected);
    assert!(firefox.size_bytes > 200 * 1024 * 1024);

    let aur = programs.iter().find(|p| p.name == "my-aur-tool").unwrap();
    assert_eq!(aur.source, "aur");

    let kernel = programs.iter().find(|p| p.name == "linux-cachyos").unwrap();
    assert!(kernel.protected, "kernel must be protected");

    // Orphans come from -Qdtq.
    assert_eq!(arch_sweep_lib::packages::orphan_names(), vec!["old-lib"]);

    // Uninstall preview: dry-run shows gtk3 would also be removed.
    let preview = arch_sweep_lib::packages::preview_uninstall("pacman:firefox").unwrap();
    assert_eq!(
        preview.command_preview,
        "pkexec pacman -Rns --noconfirm firefox"
    );
    assert_eq!(preview.also_removed, vec!["gtk3"]);
    assert!(preview.freed_bytes > firefox.size_bytes);
    assert!(!preview.protected);

    // Protected preview is flagged, and uninstall() refuses before pkexec.
    let preview = arch_sweep_lib::packages::preview_uninstall("pacman:linux-cachyos").unwrap();
    assert!(preview.protected);
    let result = arch_sweep_lib::packages::uninstall("pacman:linux-cachyos");
    assert!(!result.ok);

    // Injection attempts are rejected.
    assert!(arch_sweep_lib::packages::preview_uninstall("pacman:firefox;rm").is_err());
}
