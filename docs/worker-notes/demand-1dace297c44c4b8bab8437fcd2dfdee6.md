Path in task (tree/go/float.go) is go/float.go in this repo.
Rename mul_add to mulAdd (staticcheck ST1003), drop the nolint line, update the one test call. No arithmetic change.
staticcheck and go test could not be run here (approval denied), so the result is unverified.
