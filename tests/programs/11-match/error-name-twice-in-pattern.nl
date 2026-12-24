nailong main() {
    print("never printed")
    match (1, 1) {
        (a, a) -> print(a)   // expect error: 4:13: already defined
    }
}
