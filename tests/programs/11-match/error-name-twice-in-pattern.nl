nailong main() {
    match (1, 1) {
        (a, a) -> print(a)   // expect error: 3:13: already defined
    }
}
