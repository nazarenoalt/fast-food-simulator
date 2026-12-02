//! SPEC-010 (economía) y SPEC-011 (proveedor): caja, reputación, estadísticas y compras.

use std::collections::HashMap;

use carrito_core::clientes::{Evaluacion, estrellas_texto};
use carrito_core::economia::{Caja, EstadisticasDia, Reputacion, plata};
use carrito_core::precios::{self, CobroPendiente, Vuelto};
use carrito_core::progresion::{self, DefObjetivo, Hecho, Progresion};
use carrito_core::proveedor::{Proveedor, texto_llegada};
use godot::classes::{INode, Node};
use godot::prelude::*;

use crate::carrito::{self, Carrito};
use crate::datos::catalogo;
use crate::dia_noche::{self, DiaNoche};
use crate::hud::{self, Hud};
use crate::paquete::Paquete;
use crate::util;

pub const GRUPO: &str = "negocio";

#[derive(GodotClass)]
#[class(base=Node)]
pub struct Negocio {
    base: Base<Node>,
    caja: Caja,
    reputacion: Reputacion,
    hoy: EstadisticasDia,
    proveedor: Proveedor,
    dia_actual: u32,
    entregas: u32,
    /// REQ-PRE-01: precio de venta elegido por producto (si no está, el de referencia).
    precios: HashMap<String, f32>,
    /// REQ-PRE-07: cliente que pagó y espera el vuelto.
    cobro: Option<CobroPendiente>,
    /// Cobros terminados que `Gente` tiene que cerrar: (cliente, frase, evaluación final).
    resueltos: Vec<(u64, String, Evaluacion)>,
    /// Solo para pruebas: con cuánto paga el próximo cliente (None = al azar, REQ-PRE-06).
    pago_forzado: Option<f32>,
    pagos_justos: bool,
    /// SPEC-021: objetivos posibles, los de hoy y la experiencia.
    defs_objetivos: Vec<DefObjetivo>,
    progresion: Progresion,
    objetivos_listos: bool,
    azar: carrito_core::azar::Azar,
}

#[godot_api]
impl INode for Negocio {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            caja: Caja::default(),
            reputacion: Reputacion::default(),
            hoy: EstadisticasDia::default(),
            proveedor: Proveedor::default(),
            dia_actual: 1,
            entregas: 0,
            precios: HashMap::new(),
            cobro: None,
            resueltos: Vec::new(),
            pago_forzado: None,
            pagos_justos: false,
            defs_objetivos: Vec::new(),
            progresion: Progresion::default(),
            objetivos_listos: false,
            azar: carrito_core::azar::Azar::new(21),
        }
    }

    fn ready(&mut self) {
        self.base_mut().add_to_group(GRUPO);
        // REQ-OBJ-01: objetivos posibles (sin el archivo, no hay objetivos y el juego sigue).
        let texto = godot::classes::FileAccess::get_file_as_string("res://data/objetivos.ron").to_string();
        match progresion::cargar(&texto) {
            Ok(d) => self.defs_objetivos = d,
            Err(e) => godot_warn!("Sin objetivos: {e}"),
        }
    }

    fn physics_process(&mut self, delta: f64) {
        // REQ-PRE-09: sin vuelto en 30 s, se va sin él.
        if self.cobro.as_mut().is_some_and(|c| c.paso(delta as f32)) {
            let c = self.cobro.take().unwrap();
            let v = precios::sin_vuelto(c.paga_con);
            self.cerrar_cobro(&c, &v, "¡Me voy sin el vuelto!".into());
        }
        let yo = self.to_gd();
        let Some(dn) = util::unico::<DiaNoche>(&yo, dia_noche::GRUPO) else { return };
        let (ahora, dia) = {
            let d = dn.bind();
            (d.minuto_absoluto(), d.dia())
        };

        // REQ-OBJ-01: los objetivos del primer día (cuando el carrito ya tiene su menú).
        if !self.objetivos_listos {
            self.sortear_objetivos();
        }
        // REQ-ECO-05: al pasar las 00:00, resumen del día que terminó.
        if dia != self.dia_actual {
            // REQ-OBJ-02: "sin enojados" se cumple al terminar el día.
            self.hecho(&Hecho::FinDia);
            let cumplidos = self.progresion.cumplidos_hoy;
            let total = self.progresion.objetivos.len();
            // REQ-OBJ-08
            let texto = format!("{} · objetivos cumplidos: {cumplidos}/{total}", self.hoy.resumen(self.dia_actual));
            if let Some(mut h) = util::unico::<Hud>(&yo, hud::GRUPO) {
                h.bind_mut().mostrar_resumen(&texto);
            }
            self.hoy = EstadisticasDia::default();
            self.dia_actual = dia;
            self.sortear_objetivos();
        }

        // REQ-PRO-04: lo que llegó aparece como paquetes sobre el pallet.
        let llegados = self.proveedor.tomar_llegados(ahora);
        if !llegados.is_empty() {
            self.entregar(&llegados);
        }
    }
}

impl Negocio {
    fn entregar(&mut self, bloques: &[String]) {
        let yo = self.to_gd();
        let Some(carrito) = util::unico::<Carrito>(&yo, carrito::GRUPO) else { return };
        let pallet = carrito.bind().pos_pallet();
        let Some(mut mundo) = carrito.get_parent() else { return };
        for id in bloques {
            let Some(def) = catalogo().bloque(id) else { continue };
            // Apilados sobre el pallet, un poco corridos para que no se traben.
            let i = self.entregas % 6;
            self.entregas += 1;
            let pos = pallet + Vector3::new((i % 2) as f32 * 0.3 - 0.15, 0.25 + (i / 2) as f32 * 0.25, 0.0);
            let mut p = Paquete::crear(def.clone());
            mundo.add_child(&p);
            p.set_global_position(pos);
        }
        // REQ-SON-08: aviso sonoro de que llegó el pedido.
        crate::sonido::sonar_en(&yo, carrito_core::sonido::ids::PAQUETE_LLEGA, pallet);
        hud::avisar(
            &yo,
            &format!(
                "Llegó tu pedido ({} paquete{}) — está en el pallet",
                bloques.len(),
                if bloques.len() == 1 { "" } else { "s" }
            ),
        );
    }

    /// REQ-ECO-06, REQ-OBJ-06
    pub fn texto_hud(&self) -> String {
        format!("Caja {}   ★ {:.1}   Nivel {}", plata(self.caja.saldo), self.reputacion.0, self.progresion.nivel())
    }

    /// REQ-OBJ-04, REQ-OBJ-06: objetivos del día y experiencia, para la pantalla.
    pub fn texto_objetivos(&self) -> String {
        let nivel = self.progresion.nivel();
        let mut lineas =
            vec![format!("Nivel {nivel} · {}/{} puntos", self.progresion.xp, progresion::xp_para_nivel(nivel + 1))];
        for o in &self.progresion.objetivos {
            let nombre =
                o.def.producto.as_ref().and_then(|p| catalogo().producto(p)).map(|p| progresion::plural(&p.nombre));
            lineas.push(o.renglon(nombre.as_deref()));
        }
        lineas.join("\n")
    }

    /// REQ-OBJ-01: sortea los objetivos de hoy según el menú del carrito.
    fn sortear_objetivos(&mut self) {
        let yo = self.to_gd();
        let Some(carrito) = util::unico::<Carrito>(&yo, carrito::GRUPO) else { return };
        let menu: Vec<String> = carrito.bind().menu().into_iter().map(|i| i.producto).collect();
        let elegidos = progresion::sortear(&mut self.azar, &self.defs_objetivos, &menu);
        self.progresion.nuevo_dia(elegidos);
        self.objetivos_listos = true;
    }

    /// REQ-OBJ-03, REQ-OBJ-06: registra un hecho y paga los objetivos cumplidos.
    fn hecho(&mut self, h: &Hecho) {
        let antes = self.progresion.nivel();
        let cumplidos = self.progresion.registrar(h);
        let yo = self.to_gd();
        for c in cumplidos {
            self.caja.cobrar(c.premio);
            self.hoy.ingreso(c.premio);
            let nombre =
                c.producto.as_ref().and_then(|p| catalogo().producto(p)).map(|p| progresion::plural(&p.nombre));
            hud::avisar(
                &yo,
                &format!("¡Objetivo cumplido! {} (+{}, +{} puntos)", c.texto(nombre.as_deref()), plata(c.premio), c.xp),
            );
        }
        let ahora = self.progresion.nivel();
        if ahora > antes {
            let d = (progresion::descuento(ahora) * 100.0).round();
            hud::avisar(&yo, &format!("¡Subiste a nivel {ahora}! El proveedor te cobra {d}% menos"));
        }
    }

    /// REQ-OBJ-07: precio de un bloque del proveedor con el descuento del nivel.
    pub fn precio_bloque(&self, precio: f32) -> f32 {
        progresion::con_descuento(precio, self.progresion.nivel())
    }

    pub fn nivel(&self) -> u32 {
        self.progresion.nivel()
    }

    /// Solo para pruebas: los objetivos de hoy y la experiencia.
    pub fn progresion(&self) -> &Progresion {
        &self.progresion
    }

    /// Solo para pruebas: fija los objetivos de hoy.
    pub fn set_objetivos(&mut self, defs: Vec<DefObjetivo>) {
        self.progresion.nuevo_dia(defs);
        self.objetivos_listos = true;
    }

    /// Solo para pruebas: suma experiencia.
    pub fn sumar_xp(&mut self, xp: u32) {
        self.progresion.xp += xp;
    }

    pub fn saldo(&self) -> f32 {
        self.caja.saldo
    }

    pub fn reputacion(&self) -> f32 {
        self.reputacion.0
    }

    pub fn ventas_de_hoy(&self) -> u32 {
        self.hoy.ventas
    }

    pub fn perdidos_de_hoy(&self) -> u32 {
        self.hoy.perdidos
    }

    /// SPEC-017: el modo armado paga y cobra con la caja (REQ-ECO-02).
    pub fn caja_mut(&mut self) -> &mut Caja {
        &mut self.caja
    }

    /// REQ-TIE-02: compra en la tienda del modo armado.
    pub fn registrar_gasto(&mut self, monto: f32) {
        if monto > 0.0 {
            self.hoy.gasto(monto);
        }
    }

    /// REQ-TIE-09: venta de algo guardado.
    pub fn registrar_ingreso(&mut self, monto: f32) {
        self.hoy.ingreso(monto);
    }

    /// Solo para pruebas.
    pub fn set_saldo(&mut self, s: f32) {
        self.caja.saldo = s;
    }

    /// REQ-PRE-01: precio de referencia de un producto (`productos.ron`).
    pub fn referencia(&self, producto: &str) -> f32 {
        catalogo().producto(producto).and_then(|p| p.precio).unwrap_or(0.0)
    }

    /// REQ-PRE-01: precio de venta que eligió el jugador.
    pub fn precio(&self, producto: &str) -> f32 {
        self.precios.get(producto).copied().unwrap_or_else(|| self.referencia(producto))
    }

    /// REQ-PRE-01: sube o baja el precio de a $1.
    pub fn ajustar_precio(&mut self, producto: &str, pasos: i32) -> f32 {
        let nuevo = precios::ajustar(self.referencia(producto), self.precio(producto), pasos);
        self.precios.insert(producto.to_string(), nuevo);
        nuevo
    }

    /// REQ-PRE-03: peso de cada producto del menú al pedir.
    pub fn pesos(&self, productos: &[String]) -> Vec<f32> {
        productos.iter().map(|p| precios::peso_demanda(self.referencia(p), self.precio(p))).collect()
    }

    /// REQ-PRE-04: factor de llegada de clientes según los precios del menú.
    pub fn factor_llegada(&self, productos: &[String]) -> f32 {
        let pares: Vec<(f32, f32)> = productos.iter().map(|p| (self.referencia(p), self.precio(p))).collect();
        precios::factor_llegada(&pares)
    }

    /// REQ-PRE-06, REQ-PRE-07: el cliente paga. Si paga justo se cierra la venta y devuelve la
    /// frase; si hay vuelto queda esperando (None) y devuelve con cuánto pagó.
    pub fn cobrar(
        &mut self,
        cliente: u64,
        producto: &str,
        ev: Evaluacion,
        azar: &mut carrito_core::azar::Azar,
    ) -> Result<String, f32> {
        let paga_con = match self.pago_forzado.take() {
            Some(p) => p,
            None if self.pagos_justos => ev.pago,
            None => precios::pago_con(azar, ev.pago),
        };
        if paga_con <= ev.pago || self.cobro.is_some() {
            return Ok(self.venta(producto, &ev, ev.pago));
        }
        self.cobro = Some(CobroPendiente::nuevo(cliente, producto, ev, paga_con));
        Err(paga_con)
    }

    /// REQ-PRE-07: lo que muestra la caja (con cuánto pagó, cuánto cuesta, cuánto vas dando).
    pub fn cobro(&self) -> Option<&CobroPendiente> {
        self.cobro.as_ref()
    }

    pub fn sumar_vuelto(&mut self, monto: f32) {
        if let Some(c) = &mut self.cobro {
            c.dado += monto;
        }
    }

    pub fn borrar_vuelto(&mut self) {
        if let Some(c) = &mut self.cobro {
            c.dado = 0.0;
        }
    }

    /// REQ-PRE-08: da el vuelto juntado. Devuelve el aviso.
    pub fn dar_vuelto(&mut self) -> Option<String> {
        let c = self.cobro.take()?;
        let v = precios::dar_vuelto(c.evaluacion.pago, c.paga_con, c.dado);
        // REQ-OBJ-02: vuelto justo.
        if v.falta == 0.0 && v.sobra == 0.0 {
            self.hecho(&Hecho::VueltoJusto);
        }
        let frase = if v.falta > 0.0 {
            format!("¡Me faltan {}!", plata(v.falta))
        } else if v.sobra > 0.0 {
            format!("¡Uy, me diste {} de más!", plata(v.sobra))
        } else {
            "¡Gracias!".to_string()
        };
        Some(self.cerrar_cobro(&c, &v, frase))
    }

    fn cerrar_cobro(&mut self, c: &CobroPendiente, v: &Vuelto, frase: String) -> String {
        let ev = c.final_con(v);
        let texto = format!("{frase} {}", self.venta(&c.producto, &ev, v.cobrado));
        self.resueltos.push((c.cliente, texto.clone(), ev));
        texto
    }

    /// Cobros terminados para que el cliente se vaya (los consume `Gente`).
    pub fn tomar_resueltos(&mut self) -> Vec<(u64, String, Evaluacion)> {
        std::mem::take(&mut self.resueltos)
    }

    /// Solo para pruebas.
    pub fn set_pago_forzado(&mut self, p: Option<f32>) {
        self.pago_forzado = p;
    }

    /// Solo para pruebas: todos pagan justo (las pruebas viejas no dan vuelto).
    pub fn set_pagos_justos(&mut self, si: bool) {
        self.pagos_justos = si;
    }

    /// REQ-CLI-09, REQ-CLI-10, REQ-ECO-01, REQ-ECO-04, REQ-PRE-08: `cobrado` es lo que queda
    /// en la caja sin la propina.
    fn venta(&mut self, producto: &str, ev: &Evaluacion, cobrado: f32) -> String {
        let total = cobrado + ev.propina;
        // REQ-OBJ-02, REQ-OBJ-05
        self.hecho(&Hecho::Venta { producto: producto.to_string(), monto: total, estrellas: ev.estrellas });
        self.caja.cobrar(total);
        self.hoy.venta(total);
        self.reputacion.registrar(ev.estrellas);
        let propina = if ev.propina > 0.0 { format!(" (propina {})", plata(ev.propina)) } else { String::new() };
        format!("+{}{propina} · {}", plata(total), estrellas_texto(ev.estrellas))
    }

    /// REQ-CLI-06, REQ-CLI-10: cliente que se fue enojado.
    pub fn cliente_perdido(&mut self) {
        self.hecho(&Hecho::Enojado); // REQ-OBJ-02
        self.hoy.perdido();
        self.reputacion.registrar(1.0);
    }

    /// REQ-PRO-02, REQ-ECO-02. Devuelve el texto para avisar.
    pub fn comprar(&mut self, bloque: &str) -> Result<String, String> {
        let def = catalogo().bloque(bloque).ok_or_else(|| format!("No existe \"{bloque}\""))?.clone();
        let yo = self.to_gd();
        let ahora = util::unico::<DiaNoche>(&yo, dia_noche::GRUPO).map(|d| d.bind().minuto_absoluto()).unwrap_or(0.0);
        // REQ-OBJ-07: con el descuento del nivel.
        let precio = self.precio_bloque(def.precio);
        self.caja.pagar(precio).map_err(|e| format!("No te alcanza: faltan {}", plata(e.falta)))?;
        self.hoy.gasto(precio);
        let llega = self.proveedor.pedir(bloque, ahora);
        self.hecho(&Hecho::Compra); // REQ-OBJ-02
        Ok(format!("Pediste {} ({}) — llega {}", def.nombre, plata(precio), texto_llegada(llega, ahora)))
    }

    /// Pedidos en camino, para el panel. REQ-PRO-01
    pub fn pendientes_texto(&self) -> Vec<String> {
        let yo = self.to_gd();
        let ahora = util::unico::<DiaNoche>(&yo, dia_noche::GRUPO).map(|d| d.bind().minuto_absoluto()).unwrap_or(0.0);
        self.proveedor
            .pendientes
            .iter()
            .map(|p| {
                let nombre = catalogo().bloque(&p.bloque).map(|b| b.nombre.clone()).unwrap_or_default();
                format!("{nombre} — llega {}", texto_llegada(p.llega, ahora))
            })
            .collect()
    }
}
