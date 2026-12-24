nailong main() {
    let x = if true { 1 } else { 2 }
    print(x)                                   // expect: 1
    print(if 1 > 2 { "yes" } else { "no" })    // expect: no
    let y = if x == 1 {
        let z = 10
        z + 1
    } else {
        0
    }
    print(y)                                   // expect: 11
    if x == 1 {
        print("as a statement")                // expect: as a statement
    }
}
