nailong main() {
    print("never printed")
    match 1 {
        [a, _, _ | (b, a)] -> 1   // expect error: 4:24: already defined
    }
}
