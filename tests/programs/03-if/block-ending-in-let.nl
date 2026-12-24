nailong main() {
    print(if true {
        let y = 1
    })                     // expect: nil
    let x = if false { 1 } else {
        print("in else")   // expect: in else
        let z = 2
    }
    print(x)               // expect: nil
}
