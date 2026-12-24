nailong main() {
    if true {
        let inner = 1
    }
    print(inner)   // expect error: 5:11: undefined name
}
