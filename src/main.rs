use std::process::Command;

fn main() {
    let url = "https://github.com/packet-syntax/WinUtilExe/releases/download/1.0.2/WinUtilExe.exe";
    let output_path = "$HOME\\Downloads\\WinUtilExe.exe";

    Command::new("powershell")
        .args(&[
            "-Command",
            &format!(
                "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
                 Invoke-WebRequest -Uri '{}' -OutFile {} -UseBasicParsing",
                url, output_path
            ),
        ])
        .status()
        .expect("Failed to execute download command");

    println!("Done.");
}
