fn main() {
    let verses=[
    "a partridge in a pear tree.",
    "Two turtle doves",
    "Three French hens,",
    "Four calling birds,",
    "Five golden rings,",
    "Six geese a-laying,",
    "Seven swans a-swimming,",
    "Eight maids a-milking,",
    "Nine ladies dancing,",
    "Ten lords a-leaping,",
    "Eleven pipers piping,",
    "Twelve drummers drumming,"];
    let cardinals=["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth"];


    for iteration in 0..12{
        
        println!("On the {0} day of Christmas\nMy true love gave to me", cardinals[iteration]);
        
        let mut remaining=iteration;
        loop {
            let and=if iteration>0 && remaining==0{"and "}else{""};
            println!("{and}{0}", verses[remaining]);
            if remaining==0{
                break;
            }
            remaining-=1;
        }
        
        
        println!("");
    }

}
