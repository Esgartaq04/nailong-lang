nailong main() {
    // `_` is never bound, but the right side still runs.
    let _ = print("ran")   // expect: ran
    print(_)               // expect error: 4:11: undefined name
}
