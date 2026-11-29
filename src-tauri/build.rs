fn main() {
    println!("cargo:rerun-if-env-changed=THERMAL_BERRY_RELEASE_PUBLIC_KEY");
    let mut attributes = tauri_build::Attributes::new();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
    {
        attributes = attributes
            .windows_attributes(tauri_build::WindowsAttributes::new_without_app_manifest());
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTUAC:NO");
        println!(
            "cargo:rustc-link-arg=/MANIFESTDEPENDENCY:type='win32' name='Microsoft.Windows.Common-Controls' version='6.0.0.0' processorArchitecture='*' publicKeyToken='6595b64144ccf1df' language='*'"
        );
    }
    tauri_build::try_build(
        attributes.app_manifest(tauri_build::AppManifest::new().commands(&[
            "get_capabilities",
            "get_metrics_snapshot",
            "get_osd_settings",
            "set_osd_settings",
            "resize_osd",
            "drag_osd",
            "quit_app",
            "get_device_info",
            "get_history",
            "get_history_range",
            "get_config",
            "get_state",
            "set_config",
            "set_fan_boost",
            "set_all_fans_boost",
            "set_mode",
            "save_curve",
            "select_vendor",
            "check_write_access",
            "install_udev_rule",
            "get_autostart",
            "set_autostart",
            "get_preferences",
            "set_preferences",
            "check_for_update",
            "install_update",
            "uninstall_app",
        ])),
    )
    .expect("failed to build Tauri application");
}
