nailong main() {
    print("before")   // expect: before
    xiao qi {   // expect error: 3:5: dragons arrive in stage 2
        message -> message
    }
}
