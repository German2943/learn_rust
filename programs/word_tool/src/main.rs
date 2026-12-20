fn main() {
    let text = String::from("123 1234");
    println!("first: {}", fisrt_word(&text));
    println!("longest: {}", longest(&text));
    let arr = [1, 5, 2, 8, 1];
    println!("{0} {1}", window(&arr, 2)[0], window(&arr, 2)[1]);
}

fn fisrt_word(s: &String) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    return &s[..];
}

fn longest(s: &String) -> &str {
    let bytes = s.as_bytes();

    let mut counter = 0;

    let mut last_space = 0;
    let mut start;
    let mut longest = fisrt_word(&s);

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' || (i + 1 == s.len()) {
            if counter > longest.len() {
                start = last_space + 1;
                let finish = if item == b' ' { i } else { i + 1 };
                longest = &s[start..finish];
            }

            last_space = i;
            counter = 0;
        }
        counter = counter + 1;
    }

    return longest;
}

fn window(arr: &[i32], k: i32) -> &[i32] {
    let mut best = 0;
    let mut sum = 0;
    let mut counter = 0;
    let mut slc = arr;
    let mut prev = 0;

    for (index, &item) in arr.iter().enumerate() {
        if counter == k {
            if sum > best {
                slc = &arr[prev..index + 1];
                best = sum;
            }
            prev = index;
            counter = 0;
            sum = 0;
        }
        sum = sum + item;
        counter = counter + 1;
    }
    println!("{best}");
    return slc;
}
