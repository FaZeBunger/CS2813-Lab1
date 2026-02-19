static DOMAIN: [i32; 6] = [-2, -1, 0, 1, 2, 3];

fn forall(domain: &[i32], predicate: fn(i32) -> bool) -> bool {
    for num in domain {
        if !predicate(*num) {
            return false;
        }
    }
    return true;
}

fn exists(domain: &[i32], predicate: fn(i32) -> bool) -> bool {
    for num in domain {
        if predicate(*num) {
            return true;
        }
    }
    return false;
}

// X is even
fn p(x: i32) -> bool {
    if x % 2 == 0 {
        return true;
    }
    return false;
}

// X > 0
fn q(x: i32) -> bool {
    if x > 0 {
        return true;
    }
    return false;
}

fn main() {
    let output_1: bool;
    let output_2: bool;

    fn predicate_1(x: i32) -> bool {
        return p(x) || q(x);
    }

    fn predicate_2(x: i32) -> bool {
        return p(x) && !q(x);
    }

    output_1 = forall(&DOMAIN, predicate_1);
    output_2 = exists(&DOMAIN, predicate_2);

    println!("For all x, x is even or x is > 0: {}", output_1);
    println!(
        "There exists an x, such that x is even and x < 0: {}",
        output_2
    );
}
