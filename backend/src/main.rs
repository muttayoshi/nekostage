//! nekostage.exe: runs the engine and opens the app in the browser.

fn main() {
    let no_browser = std::env::args().any(|a| a == "--no-browser");
    let url = nekostage::start(nekostage::find_dirs());
    println!("Close this window to quit.");
    if !no_browser {
        nekostage::open_browser(&url);
    }
    loop {
        std::thread::park();
    }
}
