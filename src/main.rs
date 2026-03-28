// break statement
/*
fn main(){
    let mut count = 0;

    loop {
        println!("count = {count}");
        count += 1;

        if count ==5 {
            break;
        }
    }
}
*/

// continue statement

fn main (){
    for num in 1..=100{
        if num%2!=0{
            continue;
        }
        println!("Number: {}", num);
    }
}