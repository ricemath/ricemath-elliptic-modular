package main

import (
	"errors"
	"fmt"

	ellipticmodular "ricemath.com/elliptic-modular"
)

var _ = errors.New

func main() {
	func() {
v, err := ellipticmodular.Ellipk(0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.Ellipe(0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.Nome(0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.ParameterFromNome(0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
sn, cn, dn, err := ellipticmodular.JacobiSnCnDn(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g %.10g\n", sn, cn, dn)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.JacobiSn(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.JacobiCn(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.JacobiDn(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.JacobiAm(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
z := ellipticmodular.NewComplex(0.3, 0.2)
sn, cn, dn, err := ellipticmodular.JacobiSnCnDnComplex(z, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g) (%.10g, %.10g) (%.10g, %.10g)\n", sn.Re, sn.Im, cn.Re, cn.Im, dn.Re, dn.Im)
	}()
	fmt.Println("--end--")
	func() {
z := ellipticmodular.NewComplex(0.3, 0.2)
v, err := ellipticmodular.JacobiSnComplex(z, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
z := ellipticmodular.NewComplex(0.3, 0.2)
v, err := ellipticmodular.JacobiCnComplex(z, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
z := ellipticmodular.NewComplex(0.3, 0.2)
v, err := ellipticmodular.JacobiDnComplex(z, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
z := ellipticmodular.NewComplex(0.3, 0.1)
q := ellipticmodular.NewComplex(0.2, 0.1)
v, err := ellipticmodular.Theta1(z, q)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
z := ellipticmodular.NewComplex(0.3, 0.1)
q := ellipticmodular.NewComplex(0.2, 0.1)
v, err := ellipticmodular.Theta2(z, q)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
z := ellipticmodular.NewComplex(0.3, 0.1)
q := ellipticmodular.NewComplex(0.2, 0.1)
v, err := ellipticmodular.Theta3(z, q)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
z := ellipticmodular.NewComplex(0.3, 0.1)
q := ellipticmodular.NewComplex(0.2, 0.1)
v, err := ellipticmodular.Theta4(z, q)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.DedekindEta(tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.EisensteinE4(tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.EisensteinE6(tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.ModularDiscriminant(tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
tau := ellipticmodular.NewComplex(0.0, 1.0)
v, err := ellipticmodular.KleinJ(tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
tau := ellipticmodular.NewComplex(2.3, 0.6)
v, err := ellipticmodular.ReduceTau(tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g) %d %d %d %d %d\n", v.Tau.Re, v.Tau.Im, v.A, v.B, v.C, v.D, v.EtaRoot)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.EllipeIncomplete(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.Ellipf(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.Ellippi(0.3, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.EllippiIncomplete(0.3, 0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.CarlsonRf(1.0, 2.0, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.CarlsonRd(1.0, 2.0, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.CarlsonRc(1.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.CarlsonRj(1.0, 2.0, 3.0, 4.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.CarlsonRg(1.0, 2.0, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.JacobiSnAnyM(0.5, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.JacobiCnAnyM(0.5, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.JacobiDnAnyM(0.5, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
sn, cn, dn, err := ellipticmodular.JacobiSnCnDnAnyM(0.5, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g %.10g\n", sn, cn, dn)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.JacobiArcsn(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.JacobiArccn(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.JacobiArcdn(0.9, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.JacobiEpsilon(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
v, err := ellipticmodular.JacobiZeta(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
	}()
	fmt.Println("--end--")
	func() {
z := ellipticmodular.NewComplex(0.3, 0.1)
q := ellipticmodular.NewComplex(0.2, 0.1)
v, err := ellipticmodular.Theta1Prime(z, q)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
z := ellipticmodular.NewComplex(0.3, 0.1)
q := ellipticmodular.NewComplex(0.2, 0.1)
v, err := ellipticmodular.Theta2Prime(z, q)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
z := ellipticmodular.NewComplex(0.3, 0.1)
q := ellipticmodular.NewComplex(0.2, 0.1)
v, err := ellipticmodular.Theta3Prime(z, q)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
z := ellipticmodular.NewComplex(0.3, 0.1)
q := ellipticmodular.NewComplex(0.2, 0.1)
v, err := ellipticmodular.Theta4Prime(z, q)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
z := ellipticmodular.NewComplex(0.3, 0.1)
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.ThetaTau(z, tau)
if err != nil {
	panic(err)
}
for _, t := range v {
	fmt.Printf("(%.10g, %.10g)\n", t.Re, t.Im)
}
	}()
	fmt.Println("--end--")
	func() {
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.EisensteinE2(tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.WeierstrassG2(tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.WeierstrassG3(tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
z := ellipticmodular.NewComplex(0.3, 0.2)
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.WeierstrassP(z, tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
z := ellipticmodular.NewComplex(0.3, 0.2)
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.WeierstrassPPrime(z, tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
z := ellipticmodular.NewComplex(0.3, 0.2)
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.WeierstrassZeta(z, tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
	func() {
z := ellipticmodular.NewComplex(0.3, 0.2)
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.WeierstrassSigma(z, tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
	}()
	fmt.Println("--end--")
}
