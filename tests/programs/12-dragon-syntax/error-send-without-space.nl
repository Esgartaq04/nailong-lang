// `<-` is one token, even before a number.
nailong main() {
    let x = 0
    print("before")   // expect: before
    print(x <-1)   // expect error: 5:13: dragons arrive in stage 2
}
