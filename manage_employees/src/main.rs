use std:: io;
use std::collections::HashMap;

fn main() {
    let mut selection = String::new();
    let mut employee_map: HashMap<String, String> = HashMap::new();

    // Insert some default employees
    employee_map.insert("Jean De la Fontaine".to_string(), "Marketing".to_string());
    employee_map.insert("Pierre Bourdieu".to_string(), "Strategy".to_string());
    employee_map.insert("Molière".to_string(), "Communication".to_string());
    employee_map.insert("Napoléon Bonaparte".to_string(), "Sales".to_string());
    employee_map.insert("Louis XIV".to_string(), "Strategy".to_string());

    println!("\nWelcome to our Employee Management software!");
    loop {
        print_intro_msg();
        selection.clear();
        io::stdin()
            .read_line(&mut selection)
            .expect("Failed to read the entry");

        match selection.trim().parse() {
            Ok(sel) => {
                match sel {
                    1 => add_employee(&mut employee_map),
                    2 => see_all_employees(&employee_map),
                    3 => see_employees_by_department(&employee_map),
                    4 => remove_employee(&mut employee_map),
                    5 => return,
                    _ => {
                        println!("The number you selected does not correspond to any operation.");
                        continue;
                    },
                }
            },
            Err(_err) => {
                println!("Please select a valid number between 1 and 5.");
                continue;
            },
        }
    }
}

fn print_intro_msg() {
    println!("\nThis interface can be used to:");
    println!("\t1- Add an employee");
    println!("\t2- See all employees of the company");
    println!("\t3- See the employees from a department");
    println!("\t4- Remove an employee");
    println!("\t5- Close the software");
    println!("Please select an operation...");
}

fn add_employee(employee_map: &mut HashMap<String, String>) {
    let mut employee_name = String::new();
    let mut employee_dpt = String::new();

    println!("Please provide the employee name");
    io::stdin()
        .read_line(&mut employee_name)
        .expect("Failed to read the entry");
    employee_name = employee_name.trim().to_string();

    println!("Please provide a department for the employee ");
    io::stdin()
        .read_line(&mut employee_dpt)
        .expect("Failed to read the entry.");
    employee_dpt = employee_dpt.trim().to_string();

    if !(employee_map.contains_key(&employee_name)) {
        // That's a new employee !
        employee_map.insert(employee_name, employee_dpt);
    } else {
        println!("This employee is already assigned to another department.");
    }
}

fn see_all_employees(employee_map: &HashMap<String, String>) {

    for (name, department) in employee_map {
        println!("Name: {name}\t => \tDepartment: {department}");
    }  
}

fn see_employees_by_department(employee_map: &HashMap<String, String>) {
    let mut req_department = String::new();
    let mut found: bool = false;

    println!("Please provide a department to display");
    req_department.clear();
    io::stdin()
        .read_line(&mut req_department)
        .expect("Failed to read the entry.");
    req_department = req_department.trim().to_string();

    for (name, department) in employee_map {
        if department == &req_department {
            println!("Name: {name}\t => \tDepartment: {department}");
            found = true;
        }
    }

    if !found {
        println!("No employee was found in the {req_department} department.");
    }
}

fn remove_employee(employee_map: &mut HashMap<String, String>) {
    let mut employee_name = String::new();

    println!("Please provide the employee name");
    employee_name.clear();
    io::stdin()
        .read_line(&mut employee_name)
        .expect("Failed to read the entry");
    employee_name = employee_name.trim().to_string();

    if let None = employee_map.remove(&employee_name) {
        println!("There is no employee with this name");
    }
}

