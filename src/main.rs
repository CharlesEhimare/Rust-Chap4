fn main() {
    let name = String::from("Charles");
     
     print_name(&name);

     println!("Back in main: {}", name);
}
 
 fn print_name(n: &String){
    println!("Inside function: {}", n);


 }

