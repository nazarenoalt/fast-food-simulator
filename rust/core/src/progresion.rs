//! SPEC-021 · Objetivos del día, experiencia, nivel del puesto y descuento del proveedor.

use serde::Deserialize;

use crate::azar::Azar;

/// REQ-OBJ-01: objetivos por día.
pub const OBJETIVOS_POR_DIA: usize = 3;
/// REQ-OBJ-02: estrellas mínimas de un cliente "bien atendido".
pub const ESTRELLAS_BIEN_ATENDIDO: f32 = 4.0;

/// REQ-OBJ-02
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Tipo {
    Vender,
    Facturar,
    BienAtendidos,
    VueltoJusto,
    Abastecerse,
    SinEnojados,
}

/// Un objetivo posible de `godot/data/objetivos.ron`. REQ-OBJ-01
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DefObjetivo {
    pub id: String,
    pub tipo: Tipo,
    /// Solo para `Vender`: un producto en particular.
    #[serde(default)]
    pub producto: Option<String>,
    #[serde(default)]
    pub meta: u32,
    /// REQ-OBJ-03: plata y experiencia al cumplirlo.
    pub premio: f32,
    pub xp: u32,
}

impl DefObjetivo {
    /// Texto para la pantalla; `nombre` es el nombre en plural del producto, si tiene.
    pub fn texto(&self, nombre: Option<&str>) -> String {
        let n = self.meta;
        match self.tipo {
            Tipo::Vender => match nombre {
                Some(p) => format!("Vender {n} {p}"),
                None => format!("Vender {n} productos"),
            },
            Tipo::Facturar => format!("Facturar ${n} en el día"),
            Tipo::BienAtendidos => format!("{n} clientes con 4 estrellas o más"),
            Tipo::VueltoJusto => format!("Dar {n} vueltos justos"),
            Tipo::Abastecerse => format!("Hacer {n} compras al proveedor"),
            Tipo::SinEnojados => "Ningún cliente enojado en el día".to_string(),
        }
    }
}

/// REQ-OBJ-04: plural simple de un nombre de producto ("pancho" → "panchos", "choripán" →
/// "choripanes"); solo cambia la primera palabra ("papas en cajita" queda igual).
pub fn plural(nombre: &str) -> String {
    let (primera, resto) = nombre.split_once(' ').map(|(a, b)| (a, format!(" {b}"))).unwrap_or((nombre, String::new()));
    let p = if primera.ends_with('s') {
        primera.to_string()
    } else if let Some(raiz) = primera.strip_suffix("án") {
        format!("{raiz}anes")
    } else if primera.ends_with(['a', 'e', 'i', 'o', 'u']) {
        format!("{primera}s")
    } else {
        format!("{primera}es")
    };
    format!("{p}{resto}")
}

/// REQ-OBJ-01: valida los objetivos posibles.
pub fn validar(defs: &[DefObjetivo]) -> Result<(), String> {
    for (i, d) in defs.iter().enumerate() {
        if defs[..i].iter().any(|o| o.id == d.id) {
            return Err(format!("objetivo repetido: \"{}\"", d.id));
        }
        if d.tipo != Tipo::SinEnojados && d.meta == 0 {
            return Err(format!("\"{}\" necesita una meta mayor que 0", d.id));
        }
        if d.producto.is_some() && d.tipo != Tipo::Vender {
            return Err(format!("\"{}\": solo los de vender llevan producto", d.id));
        }
    }
    Ok(())
}

/// Lee y valida `objetivos.ron`.
pub fn cargar(texto: &str) -> Result<Vec<DefObjetivo>, crate::datos::ErrorDatos> {
    let defs: Vec<DefObjetivo> = crate::datos::parsear("objetivos.ron", texto)?;
    validar(&defs).map_err(|mensaje| crate::datos::ErrorDatos { archivo: "objetivos.ron".into(), mensaje })?;
    Ok(defs)
}

/// REQ-OBJ-01: sortea hasta 3 objetivos de tipos distintos que el carrito pueda cumplir.
pub fn sortear(azar: &mut Azar, defs: &[DefObjetivo], menu: &[String]) -> Vec<DefObjetivo> {
    let mut posibles: Vec<&DefObjetivo> =
        defs.iter().filter(|d| d.producto.as_ref().is_none_or(|p| menu.contains(p))).collect();
    let mut elegidos: Vec<DefObjetivo> = Vec::new();
    while elegidos.len() < OBJETIVOS_POR_DIA && !posibles.is_empty() {
        let d = posibles.remove(azar.entero(posibles.len()));
        if !elegidos.iter().any(|e| e.tipo == d.tipo) {
            elegidos.push(d.clone());
        }
    }
    elegidos
}

/// Algo que pasó en el juego y puede hacer avanzar un objetivo. REQ-OBJ-02
#[derive(Debug, Clone, PartialEq)]
pub enum Hecho {
    /// `monto` = lo que entró a la caja (precio más propina).
    Venta {
        producto: String,
        monto: f32,
        estrellas: f32,
    },
    VueltoJusto,
    Compra,
    Enojado,
    FinDia,
}

/// Un objetivo del día con su avance.
#[derive(Debug, Clone, PartialEq)]
pub struct Objetivo {
    pub def: DefObjetivo,
    pub avance: f32,
    pub cumplido: bool,
    /// "Sin enojados" ya no se puede cumplir hoy.
    pub perdido: bool,
}

impl Objetivo {
    fn nuevo(def: DefObjetivo) -> Self {
        Self { def, avance: 0.0, cumplido: false, perdido: false }
    }

    /// REQ-OBJ-04: "☐ Vender 15 panchos (7/15)".
    pub fn renglon(&self, nombre: Option<&str>) -> String {
        let marca = if self.cumplido {
            "☑"
        } else if self.perdido {
            "☒"
        } else {
            "☐"
        };
        let avance = match self.def.tipo {
            Tipo::SinEnojados => String::new(),
            _ => format!(" ({}/{})", (self.avance.floor() as u32).min(self.def.meta), self.def.meta),
        };
        format!("{marca} {}{avance}", self.def.texto(nombre))
    }
}

/// REQ-OBJ-05, REQ-OBJ-06: experiencia y objetivos del día.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Progresion {
    pub xp: u32,
    pub objetivos: Vec<Objetivo>,
    /// Cumplidos hoy, para el resumen (REQ-OBJ-08).
    pub cumplidos_hoy: u32,
}

impl Progresion {
    /// REQ-OBJ-01: los objetivos de un día nuevo.
    pub fn nuevo_dia(&mut self, objetivos: Vec<DefObjetivo>) {
        self.objetivos = objetivos.into_iter().map(Objetivo::nuevo).collect();
        self.cumplidos_hoy = 0;
    }

    pub fn nivel(&self) -> u32 {
        nivel(self.xp)
    }

    /// REQ-OBJ-02, REQ-OBJ-03, REQ-OBJ-05: registra un hecho y devuelve los objetivos que se
    /// cumplieron con él (el que llama paga el premio en plata; la experiencia se suma acá).
    pub fn registrar(&mut self, hecho: &Hecho) -> Vec<DefObjetivo> {
        if matches!(hecho, Hecho::Venta { .. }) {
            self.xp += 1;
        }
        let mut cumplidos = Vec::new();
        for o in self.objetivos.iter_mut().filter(|o| !o.cumplido && !o.perdido) {
            let suma = match (o.def.tipo, hecho) {
                (Tipo::Vender, Hecho::Venta { producto, .. }) => {
                    if o.def.producto.as_ref().is_none_or(|p| p == producto) { 1.0 } else { 0.0 }
                }
                (Tipo::Facturar, Hecho::Venta { monto, .. }) => *monto,
                (Tipo::BienAtendidos, Hecho::Venta { estrellas, .. }) => {
                    if *estrellas >= ESTRELLAS_BIEN_ATENDIDO {
                        1.0
                    } else {
                        0.0
                    }
                }
                (Tipo::VueltoJusto, Hecho::VueltoJusto) | (Tipo::Abastecerse, Hecho::Compra) => 1.0,
                (Tipo::SinEnojados, Hecho::Enojado) => {
                    o.perdido = true;
                    0.0
                }
                (Tipo::SinEnojados, Hecho::FinDia) => {
                    o.avance = 1.0;
                    o.cumplido = true;
                    cumplidos.push(o.def.clone());
                    0.0
                }
                _ => 0.0,
            };
            if suma > 0.0 {
                o.avance += suma;
                if o.avance >= o.def.meta as f32 {
                    o.cumplido = true;
                    cumplidos.push(o.def.clone());
                }
            }
        }
        for c in &cumplidos {
            self.xp += c.xp;
        }
        self.cumplidos_hoy += cumplidos.len() as u32;
        cumplidos
    }
}

/// REQ-OBJ-06: experiencia total para llegar al nivel `n` (1 → 0, 2 → 50, 3 → 150…).
pub fn xp_para_nivel(n: u32) -> u32 {
    25 * n * n.saturating_sub(1)
}

/// REQ-OBJ-06: nivel con `xp` puntos.
pub fn nivel(xp: u32) -> u32 {
    let mut n = 1;
    while xp_para_nivel(n + 1) <= xp {
        n += 1;
    }
    n
}

/// REQ-OBJ-07: descuento del proveedor según el nivel (0 a 0,24).
pub fn descuento(nivel: u32) -> f32 {
    (0.03 * nivel.saturating_sub(1) as f32).min(0.24)
}

/// REQ-OBJ-07: precio de un bloque con el descuento, redondeado a centavos.
pub fn con_descuento(precio: f32, nivel: u32) -> f32 {
    (precio * (1.0 - descuento(nivel)) * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn def(id: &str, tipo: Tipo, producto: Option<&str>, meta: u32) -> DefObjetivo {
        DefObjetivo { id: id.into(), tipo, producto: producto.map(Into::into), meta, premio: 20.0, xp: 10 }
    }

    fn venta(p: &str, monto: f32, estrellas: f32) -> Hecho {
        Hecho::Venta { producto: p.into(), monto, estrellas }
    }

    fn reales() -> Vec<DefObjetivo> {
        let ruta = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../godot/data/objetivos.ron");
        cargar(&std::fs::read_to_string(ruta).expect("objetivos.ron")).unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn req_obj_01_tres_objetivos_de_tipos_distintos_y_del_menu() {
        let defs = reales();
        let menu = vec!["pancho".to_string()];
        let mut azar = Azar::new(5);
        for _ in 0..50 {
            let elegidos = sortear(&mut azar, &defs, &menu);
            assert_eq!(elegidos.len(), OBJETIVOS_POR_DIA);
            for (i, e) in elegidos.iter().enumerate() {
                assert!(elegidos[..i].iter().all(|o| o.tipo != e.tipo), "tipo repetido");
                assert!(e.producto.as_ref().is_none_or(|p| menu.contains(p)), "{} no está en el menú", e.id);
            }
        }
    }

    #[test]
    fn req_obj_01_los_datos_cubren_todos_los_tipos() {
        let defs = reales();
        for t in
            [Tipo::Vender, Tipo::Facturar, Tipo::BienAtendidos, Tipo::VueltoJusto, Tipo::Abastecerse, Tipo::SinEnojados]
        {
            assert!(defs.iter().any(|d| d.tipo == t), "falta un objetivo de tipo {t:?}");
        }
        assert!(validar(&[def("a", Tipo::Vender, None, 0)]).is_err(), "meta 0");
        assert!(validar(&[def("a", Tipo::Facturar, Some("pancho"), 10)]).is_err(), "producto solo en vender");
    }

    #[test]
    fn req_obj_02_cada_tipo_avanza_con_su_hecho() {
        let mut p = Progresion::default();
        p.nuevo_dia(vec![
            def("panchos", Tipo::Vender, Some("pancho"), 2),
            def("plata", Tipo::Facturar, None, 25),
            def("bien", Tipo::BienAtendidos, None, 1),
        ]);
        assert!(p.registrar(&venta("hamburguesa", 14.0, 3.0)).is_empty());
        assert_eq!(p.objetivos[0].avance, 0.0, "otro producto no cuenta");
        let c = p.registrar(&venta("pancho", 12.0, 4.5));
        assert_eq!(c.iter().map(|d| d.id.as_str()).collect::<Vec<_>>(), ["plata", "bien"]);
        let c = p.registrar(&venta("pancho", 10.0, 2.0));
        assert_eq!(c.len(), 1);
        assert!(p.registrar(&venta("pancho", 10.0, 5.0)).is_empty(), "cada uno se cumple una vez");
        assert_eq!(p.cumplidos_hoy, 3);

        let mut q = Progresion::default();
        q.nuevo_dia(vec![
            def("vuelto", Tipo::VueltoJusto, None, 1),
            def("compras", Tipo::Abastecerse, None, 2),
            def("calma", Tipo::SinEnojados, None, 0),
        ]);
        assert_eq!(q.registrar(&Hecho::VueltoJusto).len(), 1);
        q.registrar(&Hecho::Compra);
        assert_eq!(q.registrar(&Hecho::Compra).len(), 1);
        assert_eq!(q.registrar(&Hecho::FinDia).len(), 1, "sin enojados se cumple a las 00:00");

        let mut r = Progresion::default();
        r.nuevo_dia(vec![def("calma", Tipo::SinEnojados, None, 0)]);
        r.registrar(&Hecho::Enojado);
        assert!(r.registrar(&Hecho::FinDia).is_empty(), "con un enojado ya no se cumple");
        assert!(r.objetivos[0].renglon(None).starts_with('☒'));
    }

    #[test]
    fn req_obj_04_renglon_con_marca_y_avance() {
        let mut p = Progresion::default();
        p.nuevo_dia(vec![def("panchos", Tipo::Vender, Some("pancho"), 3)]);
        p.registrar(&venta("pancho", 10.0, 3.0));
        assert_eq!(p.objetivos[0].renglon(Some("panchos")), "☐ Vender 3 panchos (1/3)");
        p.registrar(&venta("pancho", 10.0, 3.0));
        p.registrar(&venta("pancho", 10.0, 3.0));
        assert_eq!(p.objetivos[0].renglon(Some("panchos")), "☑ Vender 3 panchos (3/3)");
    }

    #[test]
    fn req_obj_04_plural_de_los_productos() {
        assert_eq!(plural("pancho"), "panchos");
        assert_eq!(plural("hamburguesa"), "hamburguesas");
        assert_eq!(plural("choripán"), "choripanes");
        assert_eq!(plural("papas en cajita"), "papas en cajita");
    }

    #[test]
    fn req_obj_05_venta_da_un_punto_y_el_objetivo_su_premio() {
        let mut p = Progresion::default();
        p.nuevo_dia(vec![def("uno", Tipo::Vender, None, 1)]);
        p.registrar(&venta("pancho", 10.0, 3.0));
        assert_eq!(p.xp, 1 + 10);
        p.registrar(&Hecho::Compra);
        assert_eq!(p.xp, 11, "comprar no da experiencia por sí solo");
    }

    #[test]
    fn req_obj_06_niveles_cada_vez_mas_lejos() {
        assert_eq!((xp_para_nivel(1), xp_para_nivel(2), xp_para_nivel(3), xp_para_nivel(4)), (0, 50, 150, 300));
        assert_eq!(nivel(0), 1);
        assert_eq!(nivel(49), 1);
        assert_eq!(nivel(50), 2);
        assert_eq!(nivel(149), 2);
        assert_eq!(nivel(300), 4);
    }

    #[test]
    fn req_obj_07_descuento_de_3_por_ciento_por_nivel_hasta_24() {
        assert_eq!(descuento(1), 0.0);
        assert!((descuento(2) - 0.03).abs() < 1e-6);
        assert!((descuento(9) - 0.24).abs() < 1e-6);
        assert!((descuento(20) - 0.24).abs() < 1e-6);
        assert_eq!(con_descuento(10.0, 2), 9.7);
        assert_eq!(con_descuento(10.0, 1), 10.0);
    }
}
