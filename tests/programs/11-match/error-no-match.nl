nailong main() {
    print("before")   // expect: before
    let v = match 3 {   // expect error: 3:13: no match
        1 -> "one"
        2 -> "two"
    }
}
