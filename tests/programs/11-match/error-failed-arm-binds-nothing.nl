nailong main() {
    match (1, 2) {
        (a, 3) -> a
        _ -> a   // expect error: 4:14: undefined name
    }
}
