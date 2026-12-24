nailong main() {
    print([if true { 1 }
        else { 2 }])   // expect error: 3:9: unexpected
}
