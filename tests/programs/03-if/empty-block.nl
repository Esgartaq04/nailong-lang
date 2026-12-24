nailong main() {
    print(if true { })                 // expect: nil
    print(if false { 1 } else { })     // expect: nil
    let x = if true {
        // only a comment
    }
    print(x)                           // expect: nil
}
