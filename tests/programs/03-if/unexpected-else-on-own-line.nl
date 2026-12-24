nailong main() {
    if true {
        print("never printed")
    }
    else {   // expect error: 5:5: unexpected
        print("never printed")
    }
}
