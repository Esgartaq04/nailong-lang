// `self` is a built-in like the others, until it is called.
nailong main() {
    let me = self
    print(me)   // expect: <nailong self>
    print([self])   // expect: [<nailong self>]
    if true {
        let self = 1
        print(self)   // expect: 1
    }
    me()   // expect error: 10:5: dragons arrive in stage 2
}
