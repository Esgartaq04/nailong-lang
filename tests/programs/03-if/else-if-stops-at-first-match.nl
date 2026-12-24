nailong main() {
    print(if false {
        print("no")
    } else if print("second") == nil {
        print("taken")          // expect: second
        "value"                 // expect: taken
    } else if print("third") == nil {
        print("no")
    } else {
        print("no")
    })                          // expect: value
}
