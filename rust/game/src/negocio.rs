//! SPEC-010 (economía) y SPEC-011 (proveedor): caja, reputación, estadísticas y compras.

use std::collections::HashMap;

use carrito_core::clientes::{Evaluacion, estrellas_texto};
use carrito_core::economia::{Caja, EstadisticasDia, Reputacion, plata};
use carrito_core::precios::{self, CobroPendiente, Vuelto};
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
        }
    }

    fn ready(&mut self) {
        self.base_mut().add_to_group(GRUPO);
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

        // REQ-ECO-05: al pasar las 00:00, resumen del día que terminó.
        if dia != self.dia_actual {
            let texto = self.hoy.resumen(self.dia_actual);
            if let Some(mut h) = util::unico::<Hud>(&yo, hud::GRUPO) {
                h.bind_mut().mostrar_resumen(&texto);
            }
            self.hoy = EstadisticasDia::default();
            self.dia_actual = dia;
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

    /// REQ-ECO-06
    pub fn texto_hud(&self) -> String {
        format!("Caja {}   ★ {:.1}", plata(self.caja.saldo), self.reputacion.0)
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
    pub fn cobrar(&mut self, cliente: u64, ev: Evaluacion, azar: &mut carrito_core::azar::Azar) -> Result<String, f32> {
        let paga_con = match self.pago_forzado.take() {
            Some(p) => p,
            None if self.pagos_justos => ev.pago,
            None => precios::pago_con(azar, ev.pago),
        };
        if paga_con <= ev.pago || self.cobro.is_some() {
            return Ok(self.venta(&ev, ev.pago));
        }
        self.cobro = Some(CobroPendiente::nuevo(cliente, ev, paga_con));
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
        let texto = format!("{frase} {}", self.venta(&ev, v.cobrado));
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
    fn venta(&mut self, ev: &Evaluacion, cobrado: f32) -> String {
        let total = cobrado + ev.propina;
        self.caja.cobrar(total);
        self.hoy.venta(total);
        self.reputacion.registrar(ev.estrellas);
        let propina = if ev.propina > 0.0 { format!(" (propina {})", plata(ev.propina)) } else { String::new() };
        format!("+{}{propina} · {}", plata(total), estrellas_texto(ev.estrellas))
    }

    /// REQ-CLI-06, REQ-CLI-10: cliente que se fue enojado.
    pub fn cliente_perdido(&mut self) {
        self.hoy.perdido();
        self.reputacion.registrar(1.0);
    }

    /// REQ-PRO-02, REQ-ECO-02. Devuelve el texto para avisar.
    pub fn comprar(&mut self, bloque: &str) -> Result<String, String> {
        let def = catalogo().bloque(bloque).ok_or_else(|| format!("No existe \"{bloque}\""))?.clone();
        let yo = self.to_gd();
        let ahora = util::unico::<DiaNoche>(&yo, dia_noche::GRUPO).map(|d| d.bind().minuto_absoluto()).unwrap_or(0.0);
        self.caja.pagar(def.precio).map_err(|e| format!("No te alcanza: faltan {}", plata(e.falta)))?;
        self.hoy.gasto(def.precio);
        let llega = self.proveedor.pedir(bloque, ahora);
        Ok(format!("Pediste {} ({}) — llega {}", def.nombre, plata(def.precio), texto_llegada(llega, ahora)))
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
