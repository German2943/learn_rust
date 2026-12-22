struct Student {
    first_name: String,
    last_name: String,
    id: u32,
    grades: [u32; 5],
}

impl Student {
    fn get_id(&self) -> u32 {
        self.id
    }
    fn grade(&mut self, grade: u32, subject: usize) {
        self.grades[subject] = grade
    }
    fn average(&self) -> f64 {
        let mut sum = 0;
        for i in self.grades {
            sum = sum + i;
        }
        f64::from(sum) / 5.0
    }
    fn best_grade(&self) -> u32 {
        let mut best = 0;
        for i in self.grades {
            if i > best {
                best = i;
            }
        }
        best
    }
    fn get_graded(&self) -> &[u32] {
        let mut cap: usize = 0;
        for (index, &grade) in self.grades.iter().enumerate() {
            if grade == 0 {
                break;
            }
            cap = index;
        }
        &self.grades[..cap + 1]
    }

    fn create(first: String, last: String, id: u32, arr: [u32; 5]) -> Student {
        Student {
            first_name: first,
            last_name: last,
            id,
            grades: arr,
        }
    }
}
fn main() {
    let mut s1 = Student::create(
        String::from("All"),
        String::from("Might"),
        12345,
        [2, 3, 5, 0, 0],
    );
    s1.grade(10, 3);
    let graded = s1.get_graded();
    let id = s1.get_id();
    let best = s1.best_grade();
    let avg = s1.average();
    let first = s1.first_name.clone();
    let last = s1.last_name.clone();
    println!("id: {id}");
    println!("full name: {first} {last}");
    println!("best grade: {best}");
    println!("average: {avg}");
    println!("grades so far: {graded:?}");
}
