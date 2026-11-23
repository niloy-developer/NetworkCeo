use std::{ process::Command};

fn general(args: &[&str]) -> String {
    let mut cmd = Command::new("nmcli");
    cmd.env("LC_ALL", "C");
    cmd.args(args);

    let output = cmd.output().expect("Error in the Kernal process");

    if output.status.success(){
        return String::from_utf8_lossy(&output.stdout).into_owned();
    } else {
        return String::from_utf8_lossy(&output.stderr).into_owned();
    }
}

// Connection Management nmcli

pub fn list (active: bool, fields: Option<String>) -> String{
    let mut args: Vec<&str> = Vec::new();
    if let Some(f) = &fields{
        args.push("-f");
        args.push(f);
    }
    
    args.push("connection");
    args.push("show");
    
    if active {
        args.push("--active");
    }

   return general(&args);

}

pub fn of_connection (id: &str, i:bool)-> String {
    let mut args: Vec<&str> = Vec::new();

        args.push("connection");
    if i {
        args.push("up");
    } else {
        args.push("down");
    }
        args.push(id);


    return general(&args);
}

pub fn delete_cn(id: &str) -> String{
   return general(&["Connection", "delete", id]);
}

pub fn clone_cn(id:String, name: String) -> String {
    return general(&["connection", "clone", &id, &name]);

}

// pub fn dns_cn () -> String {
//     Here is the code for DNS that is under way currently
// }