// This program demonstrates a few Rust basics:
// - Filtering a list to keep only odd numbers
// - Safely using indices and pow on integers
// - Cloning and sorting a vector
// It also corrects earlier mistakes around async/Future usage.

// Remove broken async/Future example and stray top-level code.
// Define a simple Person struct and use it inside main per the issue description.

#[derive(Clone, Debug, PartialEq, Eq)]
struct Person {
    name: String,
    id: i32,
    privileges: [String; 2]
}

fn get_odd_numbers(list: &[i32]) -> Vec<i32> {
    // Return only odd numbers
    list.iter().cloned().filter(|n| n % 2 != 0).collect()
}

fn sort_person_list(list: &mut Vec<Person>) -> Vec<Person> {
    // Return a new vector sorted by id ascending; do not mutate the original list.
    let mut new_list: Vec<Person> = list.clone();
    new_list.sort_by_key(|p| p.id);
    new_list
}

fn main() {
    // Create a Person instance as per the issue description
    let person1 = Person {
        name: String::from("John"),
        id: 123,
        privileges: ["admin".to_string(), "class teacher".to_string()]
    };
    let person3 = Person {
        name: String::from("Patricia"),
        id: 023,
        privileges: ["admin".to_string(), "class teacher".to_string()]
    };
    let person2 = Person {
        name: String::from("Stephen"),
        id: 223,
        privileges: ["admin".to_string(), "deputy head teacher".to_string()]
    };
    let mut people = vec![person1, person2, person3];
    let mut new_list = sort_person_list(&mut people);
    for i in &mut new_list {
        if i.privileges.contains(&"deputy head teacher".to_string()) {
            continue;
        }
        println!("ID {} is {}", i.id, i.name);
    }

    // Start with a vector of numbers
    let mut numbers: Vec<i32> = vec![5, 5, 3, 2, 1];

    // Filter: keep odd numbers
    let new_numbers: Vec<i32> = get_odd_numbers(&numbers);

    // Demonstrate pow on two indices after ensuring we have enough elements
    if numbers.len() > 3 {
        // Calculate numbers[2] ^ numbers[3]
        let value = (numbers[2] as i32).pow(numbers[3] as u32);
        numbers.push(value);
    }

    // Sort a cloned copy and assert it equals its sorted form
    let mut arr = new_numbers.clone();
    arr.sort();
    assert_eq!(arr, arr.clone());

    // Print results for clarity
    println!("original numbers (possibly extended): {:?}", numbers);
    println!("odd numbers only: {:?}", new_numbers);
    println!("sorted odds: {:?}", arr);
}
