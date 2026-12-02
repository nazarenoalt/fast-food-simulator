//! SPEC-020 · Precios y cobro: precio elegido, demanda, caro para lo que es, billetes y vuelto.

use crate::azar::Azar;
use crate::clientes::{self, Evaluacion};

/// REQ-PRE-01: el precio va de la mitad al doble del de referencia.
pub const FACTOR_MIN: f32 = 0.5;
pub const FACTOR_MAX: f32 = 2.0;
/// REQ-PRE-06: billetes con los que paga un cliente.
pub const BILLETES_PAGO: [f32; 5] = [5.0, 10.0, 20.0, 50.0, 100.0];
/// REQ-PRE-07: monedas y billetes para armar el vuelto.
pub const VUELTO: [f32; 5] = [1.0, 2.0, 5.0, 10.0, 20.0];
/// REQ-PRE-08: estrellas menos si el vuelto es de menos.
pub const PENALIDAD_VUELTO_CORTO: f32 = 1.5;
/// REQ-PRE-09: segundos que espera el vuelto y estrellas menos si se va sin él.
pub const ESPERA_VUELTO_S: f32 = 30.0;
pub const PENALIDAD_SIN_VUELTO: f32 = 2.0;

/// REQ-PRE-01: límites del precio (en pesos enteros) para una referencia.
pub fn limites(referencia: f32) -> (f32, f32) {
    let min = (referencia * FACTOR_MIN).ceil().max(1.0);
    let max = (referencia * FACTOR_MAX).floor().max(min);
    (min, max)
}

/// REQ-PRE-01: sube o baja el precio de a $1 (`pasos` puede ser negativo), dentro de los límites.
pub fn ajustar(referencia: f32, precio: f32, pasos: i32) -> f32 {
    let (min, max) = limites(referencia);
    (precio.round() + pasos as f32).clamp(min, max)
}

/// REQ-PRE-03: cuánto pesa un producto al pedir según su precio.
pub fn peso_demanda(referencia: f32, precio: f32) -> f32 {
    if precio <= 0.0 || referencia <= 0.0 {
        return 1.0;
    }
    (referencia / precio).powi(2)
}

/// REQ-PRE-04: factor de llegada de clientes; `menu` = (referencia, precio) de cada producto.
pub fn factor_llegada(menu: &[(f32, f32)]) -> f32 {
    if menu.is_empty() {
        return 1.0;
    }
    let suma: f32 = menu.iter().map(|&(r, p)| peso_demanda(r, p)).sum();
    (suma / menu.len() as f32).clamp(0.3, 1.5)
}

/// REQ-PRE-05: estrellas menos por cobrar más que la referencia (barato no suma).
pub fn penalidad_caro(referencia: f32, precio: f32) -> f32 {
    if referencia <= 0.0 {
        return 0.0;
    }
    (2.0 * (precio / referencia - 1.0)).clamp(0.0, 2.0)
}

/// REQ-PRE-02, REQ-PRE-05: aplica lo caro a una evaluación y recalcula la propina.
pub fn ajustar_evaluacion(ev: Evaluacion, referencia: f32) -> Evaluacion {
    let estrellas = (ev.estrellas - penalidad_caro(referencia, ev.pago)).max(1.0);
    Evaluacion { estrellas, propina: clientes::propina(ev.pago, estrellas), ..ev }
}

/// REQ-PRE-06: con cuánto paga un cliente algo que cuesta `monto`.
pub fn pago_con(azar: &mut Azar, monto: f32) -> f32 {
    let r = azar.real();
    if r < 0.3 {
        return monto;
    }
    let Some(i) = BILLETES_PAGO.iter().position(|&b| b >= monto) else {
        return (monto / 100.0).ceil() * 100.0;
    };
    // El siguiente billete (20%); con el más grande, el mismo.
    if r >= 0.8 { BILLETES_PAGO[(i + 1).min(BILLETES_PAGO.len() - 1)] } else { BILLETES_PAGO[i] }
}

/// REQ-PRE-08: cómo terminó el cobro.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vuelto {
    /// Lo que entra en la caja (sin la propina).
    pub cobrado: f32,
    pub falta: f32,
    pub sobra: f32,
    /// Estrellas menos.
    pub penalidad: f32,
}

/// REQ-PRE-08: resultado de dar `dado` de vuelto a quien pagó `paga_con` algo de `precio`.
pub fn dar_vuelto(precio: f32, paga_con: f32, dado: f32) -> Vuelto {
    let debido = (paga_con - precio).max(0.0);
    let falta = (debido - dado).max(0.0);
    let sobra = (dado - debido).max(0.0);
    let penalidad = if falta > 0.0 { PENALIDAD_VUELTO_CORTO } else { 0.0 };
    Vuelto { cobrado: paga_con - dado, falta, sobra, penalidad }
}

/// REQ-PRE-09: se fue sin el vuelto.
pub fn sin_vuelto(paga_con: f32) -> Vuelto {
    Vuelto { cobrado: paga_con, falta: 0.0, sobra: 0.0, penalidad: PENALIDAD_SIN_VUELTO }
}

/// Un cliente que pagó y espera el vuelto. REQ-PRE-07, REQ-PRE-09
#[derive(Debug, Clone, PartialEq)]
pub struct CobroPendiente {
    pub cliente: u64,
    /// Lo que compró (para los objetivos, SPEC-021).
    pub producto: String,
    pub evaluacion: Evaluacion,
    pub paga_con: f32,
    /// Lo que el jugador va juntando para dar.
    pub dado: f32,
    pub espera: f32,
}

impl CobroPendiente {
    pub fn nuevo(cliente: u64, producto: &str, evaluacion: Evaluacion, paga_con: f32) -> Self {
        Self { cliente, producto: producto.to_string(), evaluacion, paga_con, dado: 0.0, espera: 0.0 }
    }

    /// Pasa el tiempo; true si se cansó de esperar el vuelto. REQ-PRE-09
    pub fn paso(&mut self, dt: f32) -> bool {
        self.espera += dt;
        self.espera >= ESPERA_VUELTO_S
    }

    /// La evaluación final con la penalidad del vuelto. REQ-PRE-08
    pub fn final_con(&self, v: &Vuelto) -> Evaluacion {
        let estrellas = (self.evaluacion.estrellas - v.penalidad).max(1.0);
        Evaluacion { estrellas, ..self.evaluacion }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn req_pre_01_precio_de_a_un_peso_entre_la_mitad_y_el_doble() {
        assert_eq!(limites(10.0), (5.0, 20.0));
        assert_eq!(limites(15.0), (8.0, 30.0));
        assert_eq!(ajustar(10.0, 10.0, 1), 11.0);
        assert_eq!(ajustar(10.0, 10.0, -3), 7.0);
        assert_eq!(ajustar(10.0, 20.0, 1), 20.0, "no pasa del doble");
        assert_eq!(ajustar(10.0, 5.0, -1), 5.0, "no baja de la mitad");
    }

    #[test]
    fn req_pre_03_el_mas_caro_se_pide_menos() {
        assert_eq!(peso_demanda(10.0, 10.0), 1.0);
        assert!(peso_demanda(10.0, 15.0) < 1.0);
        assert!(peso_demanda(10.0, 8.0) > 1.0);
    }

    #[test]
    fn req_pre_03_el_pedido_sigue_los_pesos() {
        let item = |p: &str| clientes::ItemMenu { producto: p.into(), aderezos: vec![] };
        let menu = [item("pancho"), item("hamburguesa")];
        let pesos = [peso_demanda(10.0, 10.0), peso_demanda(14.0, 28.0)];
        let mut azar = Azar::new(3);
        let panchos = (0..2000)
            .filter(|_| clientes::generar_pedido_con_pesos(&mut azar, &menu, &pesos, &[]).producto == "pancho")
            .count();
        // 1 contra 0,25: el pancho sale ~80% de las veces.
        assert!((1500..1700).contains(&panchos), "{panchos}");
    }

    #[test]
    fn req_pre_04_la_llegada_sigue_al_promedio_de_los_pesos() {
        assert_eq!(factor_llegada(&[(10.0, 10.0), (14.0, 14.0)]), 1.0);
        assert!(factor_llegada(&[(10.0, 15.0), (14.0, 14.0)]) < 1.0);
        assert_eq!(factor_llegada(&[(10.0, 20.0)]), 0.3, "mínimo 0,3");
        assert_eq!(factor_llegada(&[(10.0, 5.0)]), 1.5, "máximo 1,5");
        assert_eq!(factor_llegada(&[]), 1.0);
    }

    #[test]
    fn req_pre_05_caro_resta_estrellas_y_barato_no_suma() {
        assert_eq!(penalidad_caro(10.0, 10.0), 0.0);
        assert_eq!(penalidad_caro(10.0, 8.0), 0.0);
        assert!((penalidad_caro(10.0, 15.0) - 1.0).abs() < 1e-6);
        assert_eq!(penalidad_caro(10.0, 30.0), 2.0);
        let ev = Evaluacion { estrellas: 5.0, pago: 15.0, propina: clientes::propina(15.0, 5.0) };
        let caro = ajustar_evaluacion(ev, 10.0);
        assert!((caro.estrellas - 4.0).abs() < 1e-6);
        assert!(caro.propina < ev.propina, "con menos estrellas, menos propina");
        let pesimo = Evaluacion { estrellas: 1.5, pago: 20.0, propina: 0.0 };
        assert_eq!(ajustar_evaluacion(pesimo, 10.0).estrellas, 1.0, "mínimo 1");
    }

    #[test]
    fn req_pre_06_paga_justo_o_con_el_billete_que_alcanza() {
        let mut azar = Azar::new(7);
        let (mut justo, mut chico, mut siguiente) = (0, 0, 0);
        for _ in 0..1000 {
            match pago_con(&mut azar, 14.0) {
                14.0 => justo += 1,
                20.0 => chico += 1,
                50.0 => siguiente += 1,
                otro => panic!("pagó con {otro}"),
            }
        }
        assert!((240..360).contains(&justo), "{justo}");
        assert!((430..570).contains(&chico), "{chico}");
        assert!((150..250).contains(&siguiente), "{siguiente}");
        for _ in 0..50 {
            assert!([130.0, 200.0].contains(&pago_con(&mut azar, 130.0)));
        }
    }

    #[test]
    fn req_pre_08_vuelto_justo_corto_o_de_mas() {
        let justo = dar_vuelto(14.0, 20.0, 6.0);
        assert_eq!((justo.cobrado, justo.falta, justo.sobra, justo.penalidad), (14.0, 0.0, 0.0, 0.0));
        let corto = dar_vuelto(14.0, 20.0, 4.0);
        assert_eq!((corto.cobrado, corto.falta, corto.penalidad), (16.0, 2.0, PENALIDAD_VUELTO_CORTO));
        let de_mas = dar_vuelto(14.0, 20.0, 10.0);
        assert_eq!((de_mas.cobrado, de_mas.sobra, de_mas.penalidad), (10.0, 4.0, 0.0));
    }

    #[test]
    fn req_pre_09_sin_vuelto_se_va_a_los_30_segundos() {
        let ev = Evaluacion { estrellas: 4.0, pago: 14.0, propina: 0.0 };
        let mut c = CobroPendiente::nuevo(1, "hamburguesa", ev, 20.0);
        assert!(!c.paso(29.0));
        assert!(c.paso(1.0));
        let v = sin_vuelto(c.paga_con);
        assert_eq!(v.cobrado, 20.0);
        assert_eq!(c.final_con(&v).estrellas, 2.0);
        assert_eq!(c.final_con(&dar_vuelto(14.0, 20.0, 6.0)).estrellas, 4.0);
    }
}
