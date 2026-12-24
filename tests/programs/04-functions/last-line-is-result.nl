nailong answer() {
    42
}

nailong add_then_double(a, b) {
    let sum = a + b
    sum * 2
}

nailong ends_with_let() {
    let unused = 1
}

nailong empty() { }

nailong main() {
    print(answer())                // expect: 42
    print(add_then_double(1, 2))   // expect: 6
    print(ends_with_let())         // expect: nil
    print(empty())                 // expect: nil
}
