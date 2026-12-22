use std::env;
fn main() {
    let args: Vec<String> = env::args().collect();

    let mut tasks:Vec<String> = vec![String::from("First Task")];

    if args.len() < 2 {
        println!("Provide a command");
        return;
    }
    let command: &String = &args[1];
    if command == "addtask"{
        if args.len() < 3 {
        println!("Provide a task");
        return;
    }
        let new_task: &String = &args[2];
        tasks.push(new_task.to_string());
        println!("{:?}", tasks);
    }
    else if command == "removetask" {
        if args.len() < 3 {
        println!("Provide a task");
        return;
    }
        let new_task: &String = &args[2];
        tasks.retain(|task| task != new_task);
        println!("{:?}", tasks);
    }else if command == "printtask"{
        println!("{:?}", tasks);
    }

    
}
