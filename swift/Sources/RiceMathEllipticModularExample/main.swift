import RiceMathEllipticModular

print(try ellipk(m: 0.5))
let r = try jacobiSnCnDn(u: 0.5, m: 0.3)
print(r.sn, r.cn, r.dn)
do {
    _ = try ellipk(m: 2.0)
} catch let e as EllipticError {
    print("\(e.kind) \(e.field): \(e.reason)")
}
let k = try ellipk(m: Measured(value: 0.5, stdDev: 0.01))
print(k.value, k.stdDev, k.note)
