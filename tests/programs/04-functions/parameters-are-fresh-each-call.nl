nailong count(n) {
    if n == 0 { "done" } else {
        let before = n
        let _ = count(n - 1)
        print(before)
        print(n)
    }
}

nailong main() {
    let n = 100
    count(2)
    // expect: 1
    // expect: 1
    // expect: 2
    // expect: 2
    print(n)   // expect: 100
}
