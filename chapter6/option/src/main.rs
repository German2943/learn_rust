fn main() {
    let some_number = Some(5);
    let some_char = Some('e');

    let absent_number: Option<i32> = None;
}

/*


<T> is a generic type parameter, it means that the
Some variant of the Option type can hold any kind of
data or type

also, each concrete type that is used in place of
<T< makes the overall Option<T> type a different type

defining my own Option enum would cause an error at
the last assignment, since my definition would take
precedence over the Option keyword but not over the
bare None keyword. Hence, let absent_number: Option<i32> = None;
would be stating the variable's type as my Option
enum but trying to assign it the None value
from standard Option enum. If I would define
my own Option, I would have to write Option::None
at the right side to use my own definition
*/
