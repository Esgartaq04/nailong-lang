nailong main() {
    let n = 3
    print(if n == 1 { "one" } else if n == 3 { "three" } else { "many" })   // expect: three
    let m = 7
    print(if m == 1 {
        "one"
    } else if m == 3 {
        "three"
    } else {
        "many"
    })                                                                      // expect: many
    print(if m == 1 { 1 } else if m == 3 { 3 })                             // expect: nil
}
