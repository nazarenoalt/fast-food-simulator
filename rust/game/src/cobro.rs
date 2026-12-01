//! SPEC-020 · Caja (V): darle el vuelto al cliente que pagó con un billete. REQ-PRE-07

use std::cell::Cell;

use carrito_core::economia::plata;
use carrito_core::precios::VUELTO;
use godot::builtin::Side;
use godot::classes::control::LayoutPreset;
use godot::classes::input::MouseMode;
use godot::classes::{Button, CanvasLayer, HBoxContainer, ICanvasLayer, Input, Label, PanelContainer, VBoxContainer};
use godot::prelude::*;

use crate::hud;
use crate::negocio::{self, Negocio};
use crate::util;

thread_local! {
    static ABIERTA: Cell<bool> = const { Cell::new(false) };
}

/// El jugador no captura el mouse mientras la caja está abierta.
pub fn abierta() -> bool {
    ABIERTA.with(|a| a.get())
}

#[derive(GodotClass)]
#[class(base=CanvasLayer, init)]
pub struct Cobro {
    base: Base<CanvasLayer>,
    panel: Option<Gd<PanelContainer>>,
    estado: Option<Gd<Label>>,
}

impl Cobro {
    fn negocio(&self) -> Option<Gd<Negocio>> {
        util::unico::<Negocio>(&self.to_gd(), negocio::GRUPO)
    }

    fn mostrar(&mut self, abrir: bool) {
        ABIERTA.with(|a| a.set(abrir));
        if let Some(p) = &mut self.panel {
            p.set_visible(abrir);
        }
        Input::singleton().set_mouse_mode(if abrir { MouseMode::VISIBLE } else { MouseMode::CAPTURED });
    }

    fn alternar(&mut self) {
        let hay = self.negocio().is_some_and(|n| n.bind().cobro().is_some());
        if !abierta() && !hay {
            hud::avisar(&self.to_gd(), "Nadie espera vuelto");
            return;
        }
        self.mostrar(!abierta());
    }

    fn sumar(&mut self, monto: f32) {
        if let Some(mut n) = self.negocio() {
            n.bind_mut().sumar_vuelto(monto);
        }
    }

    fn borrar(&mut self) {
        if let Some(mut n) = self.negocio() {
            n.bind_mut().borrar_vuelto();
        }
    }

    /// REQ-PRE-08
    fn dar(&mut self) {
        let texto = self.negocio().and_then(|mut n| n.bind_mut().dar_vuelto());
        if let Some(t) = texto {
            hud::avisar(&self.to_gd(), &t);
        }
        self.mostrar(false);
    }

    fn boton(&self, texto: &str, accion: impl Fn(&mut Self) + 'static) -> Gd<Button> {
        let mut b = Button::new_alloc();
        b.set_text(texto);
        b.set_custom_minimum_size(Vector2::new(64.0, 40.0));
        let yo = self.to_gd();
        b.signals().pressed().connect(move || {
            let mut c = yo.clone();
            accion(&mut c.bind_mut());
        });
        b
    }
}

#[godot_api]
impl ICanvasLayer for Cobro {
    fn ready(&mut self) {
        ABIERTA.with(|a| a.set(false));
        let mut mapa = godot::classes::InputMap::singleton();
        if !mapa.has_action("cobrar") {
            mapa.add_action("cobrar");
            let mut ev = godot::classes::InputEventKey::new_gd();
            ev.set_physical_keycode(godot::global::Key::V);
            mapa.action_add_event("cobrar", &ev);
        }
        self.base_mut().set_layer(6);
        let mut panel = PanelContainer::new_alloc();
        panel.set_anchors_preset(LayoutPreset::CENTER);
        panel.set_offset(Side::LEFT, -230.0);
        panel.set_offset(Side::RIGHT, 230.0);
        panel.set_offset(Side::TOP, -130.0);
        panel.set_offset(Side::BOTTOM, 130.0);
        let mut v = VBoxContainer::new_alloc();
        v.add_theme_constant_override("separation", 10);
        panel.add_child(&v);
        let mut titulo = Label::new_alloc();
        titulo.set_text("Caja — dale el vuelto");
        titulo.add_theme_font_size_override("font_size", 22);
        v.add_child(&titulo);
        let estado = Label::new_alloc();
        v.add_child(&estado);
        // REQ-PRE-07: monedas y billetes para el vuelto.
        let mut fila = HBoxContainer::new_alloc();
        for m in VUELTO {
            fila.add_child(&self.boton(&plata(m), move |c| c.sumar(m)));
        }
        v.add_child(&fila);
        let mut acciones = HBoxContainer::new_alloc();
        acciones.add_child(&self.boton("Borrar", |c| c.borrar()));
        acciones.add_child(&self.boton("Dar vuelto", |c| c.dar()));
        v.add_child(&acciones);
        let mut ayuda = Label::new_alloc();
        ayuda.set_text("V para cerrar (el cliente sigue esperando).");
        ayuda.set_modulate(Color::from_rgba(1.0, 1.0, 1.0, 0.7));
        v.add_child(&ayuda);
        panel.set_visible(false);
        self.base_mut().add_child(&panel);
        self.panel = Some(panel);
        self.estado = Some(estado);
    }

    fn process(&mut self, _delta: f64) {
        if Input::singleton().is_action_just_pressed("cobrar")
            && !crate::armado::escribiendo()
            && !crate::tienda::abierta()
        {
            self.alternar();
        }
        if !abierta() {
            return;
        }
        let datos = self.negocio().and_then(|n| {
            let b = n.bind();
            b.cobro().map(|c| (c.paga_con, c.evaluacion.pago, c.dado, c.espera))
        });
        // REQ-PRE-09: si el cliente se fue (o no hay a quién cobrar), se cierra sola.
        let Some((paga_con, precio, dado, espera)) = datos else {
            self.mostrar(false);
            return;
        };
        let quedan = (carrito_core::precios::ESPERA_VUELTO_S - espera).max(0.0);
        if let Some(l) = &mut self.estado {
            l.set_text(&format!(
                "Pagó con {}  ·  cuesta {}\nVas dando: {}   (espera {:.0} s más)",
                plata(paga_con),
                plata(precio),
                plata(dado),
                quedan
            ));
        }
    }
}
