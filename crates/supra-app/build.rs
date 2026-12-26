fn main() {
    slint_build::compile("ui/main.slint").expect("Slint UI compilation failed");
    #[cfg(windows)] {
        let mut res = winresource::WindowsResource::new();
        res.set("ProductName", "Supra HR");
        res.set("FileDescription", "Supra HR - Human Resources Management");
        let _ = res.compile();
    }
}
