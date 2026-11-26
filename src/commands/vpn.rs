use std::process::Command;

fn general(args: &[&str]) {
    let mut cmd = Command::new("nmcli");
    cmd.env("LC_ALL", "C");
    cmd.args(args);

    let output = cmd.output().expect("Error in the Kernal process");

    if output.status.success() {
        print!("{}", String::from_utf8_lossy(&output.stdout).into_owned());
    } else {
        eprint!("{}", String::from_utf8_lossy(&output.stderr).into_owned());
    }
}
fn out (args: &[&str]) -> String {
    let mut cmd = Command::new("nmcli");
    cmd.env("LC_ALL", "C");
    cmd.args(args);

    let output = cmd.output().expect("Error in the Kernal process");
    if output.status.success() {
        String::from_utf8_lossy(&output.stdout).into_owned()
    } else {
         String::from_utf8_lossy(&output.stderr).into_owned()
    }
}

pub fn list_vc () {
    let data = out(&[ "-t", "-f", "TYPE,UUID,STATE,NAME", "connection", "show"]);
    for lines in data.lines() {
        let parts: Vec<&str> = lines.split(":").collect();
        if let [vpn_type , uuid, state, name] = parts.as_slice() {
        if *vpn_type == "vpn" || *vpn_type == "wiregaurd" {
            println!("{name}, {uuid}, {state}");
        }
        }
    }
}
pub fn import_vc (cn_type: String, path: String) {
    general(&["connection", "import", "type", &cn_type , "file", &path]);
}
pub fn export_vc (id: String, path: String) {
    general(&["connection", "export", &id, &path]);
}
pub fn on_vpn (id: String) {
    general(&["connection", "up", &id]);
}
pub fn off_vpn (id: String) {
    general(&["connection", "down", &id]);
}