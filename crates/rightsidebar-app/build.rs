fn main() {
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("../../Assets/app.ico");
        res.set_manifest_file("../../app.manifest");
        res.set("ProductName", "RightSidebar");
        res.set("FileDescription", "Native Rust right-edge AppBar sidebar for Windows 11");
        let _ = res.compile();
    }
}
