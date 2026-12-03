package ellipticmodular_test

import (
	"errors"
	"fmt"

	ellipticmodular "github.com/ricemath/ricemath-elliptic-modular-rust/go"
)

// Each example uses the first successful values.tsv row for its function;
// the combined Jacobi calls use the first sn row (the cn and dn inputs agree).
func ExampleEllipk() {
	// docs:start
	k, err := ellipticmodular.Ellipk(0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("ellipk: %.10g\n", k)
	// docs:end

	// Output:
	// ellipk: 1.570796327
}

func ExampleJacobiSnCnDn() {
	sn, cn, dn, err := ellipticmodular.JacobiSnCnDn(0.0, 0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("jacobi_sn_cn_dn: %.10g %.10g %.10g\n", sn, cn, dn)
	// Output:
	// jacobi_sn_cn_dn: 0 1 1
}

func ExampleJacobiSnCnDnComplex() {
	z := ellipticmodular.NewComplex(0.0, 0.0)
	sn, cn, dn, err := ellipticmodular.JacobiSnCnDnComplex(z, 0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("jacobi_sn_cn_dn_complex: (%.10g, %.10g) (%.10g, %.10g) (%.10g, %.10g)\n",
		sn.Re, sn.Im, cn.Re, cn.Im, dn.Re, dn.Im)
	// Output:
	// jacobi_sn_cn_dn_complex: (0, 0) (1, -0) (1, -0)
}

func ExampleNome() {
	q, err := ellipticmodular.Nome(0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("nome: %.10g\n", q)
	// Output:
	// nome: 0
}

// The first error row of values.tsv is ellipk(1), with category NoValue.
func Example_errors() {
	// docs:start
	_, err := ellipticmodular.Ellipk(1.0)
	fmt.Printf("no value: %t\n", errors.Is(err, ellipticmodular.ErrNoValue))
	var detail *ellipticmodular.NoValueError
	if errors.As(err, &detail) {
		fmt.Printf("reason: %s\n", detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
	// docs:end

	// Output:
	// no value: true
	// reason: K(1) is infinite
	// error: no value: K(1) is infinite
}
