# Cómo se juega

## Controles
| Tecla | Acción |
|---|---|
| W A S D | Moverse |
| Mouse | Mirar |
| Shift | Correr |
| Espacio | Saltar |
| Clic izquierdo | Agarrar (comida, paquetes y bolsas, también del estante) / colocar lo que tenés en la mano donde apunta la cruz blanca / con la mano libre, sacar o colgar el cartel de cerrado (igual que E) |
| Clic derecho | Tirar lo que tenés en la mano hacia la cruz |
| E | Usar: prender el hervidor, la plancha o la parrilla, abrir y cerrar la heladera, la puerta del carrito (carro grande, kiosco, food truck y tráiler) o las puertas y cajones de las alacenas, prender cada cuba de la freidora, bajar o subir el colador, pelar o cortar una papa (con el pelapapas o el cuchillo en la mano), sacar o volver a colgar el cartel de cerrado (desde la vereda, en el frente del carrito), dar vuelta una hamburguesa, un chorizo o un pan, sacar del depósito, volcar todas las salchichas de un paquete en el hervidor (con el paquete en la mano), poner aderezo (con la comida en la mano), recargar un pomo (con el repuesto en la mano), echar carbón en la parrilla (con la bolsa en la mano) |
| Tab | Panel del proveedor: comprar mercadería y elegir los precios de venta |
| V | Caja: darle el vuelto al cliente que pagó con un billete |
| B | Modo armado: poner, mover, guardar y vender accesorios; con Tab adentro, color, logo, bases e inventario ([SPEC-017](specs/017-tienda.md), [SPEC-027](specs/027-ampliaciones.md), [SPEC-028](specs/028-logo.md)) |
| T | Tiempo ×30 (para ver el atardecer rápido) |
| C | Traer un cliente al instante (para probar) |
| M | Silenciar o reactivar todo el sonido |
| Esc | Soltar el mouse |

## Atender a un cliente
1. E sobre el hervidor para prenderlo.
2. E sobre el paquete de salchichas del estante y hacé clic apuntando al agua. O agarrá el
   paquete entero (clic) y apretá E sobre el hervidor: caen todas las salchichas de una.
3. Esperá a que esté cocida (el cartel lo dice y cambia de color).
4. Sacá un pan de la bolsa, dejalo en la mesada, agarrá la salchicha, apuntá la cruz al pan
   y hacé clic: la salchicha va arriba del pan y se arma el pancho.
5. Con el pancho en la mano, mirá un pomo y apretá E para ponerle el aderezo que pidió el
   cliente (está en el globo sobre su cabeza).
6. Dejá el pancho en la **bandeja roja**: el cliente lo agarra y paga. Si paga justo se va
   comiendo; si dice "Pago con $20", apretá V, armá el vuelto con las monedas y billetes y
   tocá "Dar vuelto". Si le das de menos se queja; si tardás más de 30 s se va sin él.

## Objetivos y nivel
Cada día hay 3 objetivos (arriba a la derecha, debajo de la caja): vender tantos productos,
facturar tanta plata, atender bien, dar vueltos justos, comprarle al proveedor o que no se
vaya nadie enojado. Al cumplirlos cobrás un premio y sumás puntos; cada venta también da un
punto. Con puntos sube el **nivel del puesto**, y cada nivel te da 3% de descuento en el
proveedor (hasta 24%). A las 00:00 salen objetivos nuevos ([SPEC-021](specs/021-progresion.md)).

## Precios
En el panel del proveedor (Tab) cambiás el precio de cada producto con − y +, de la mitad al
doble del de referencia. Más caro deja más plata por venta, pero lo piden menos, llegan menos
clientes y te dan menos estrellas ([SPEC-020](specs/020-precios.md)).

## Cuando se acaba algo
Tab abre el proveedor. Lo que comprás llega en una hora de juego a un pallet al lado del
carrito; llevá el paquete a un lugar libre del estante (apuntá ahí y hacé clic) y queda guardado.

## Mover cosas
Lo que agarrás queda en tu mano, abajo a la derecha. Con algo en la mano aparece una cruz
blanca en el centro: donde apunta es donde va a quedar al hacer clic (el cartel dice qué va a
pasar). Los paquetes, cajas y bolsas de papas del estante también se agarran con clic y se
llevan a cualquier lado; dejalos en un lugar libre y se vuelven a guardar.

## Agregar contenido sin tocar código
- **Un carrito nuevo:** copiá un archivo de `godot/data/carritos/` y cambiale id, medidas y anclajes.
- **Un accesorio:** agregalo en `godot/data/accesorios.ron` (categoría, forma, función).
- **Tu carrito:** editá `godot/data/carrito_jugador.ron` (base, color, anclajes, stock inicial).
  Si algo no encaja, el juego muestra el error arriba del carrito.
- **Papas fritas** ([SPEC-026](specs/026-papas.md)): `freidora` y `freidora_doble` (traen su
  colador) y `tabla_papas` (cuchillo, pelapapas y una papa) para los anclajes de mostrador,
  `cartel_cerrado` para el anclaje `cartel`, y las bolsas de papas y `pack_cajitas` en el proveedor.

## Armar el carrito
- **Food truck y tráiler** (panel de bases, Tab en el modo armado): arrancás afuera, adelante;
  dá la vuelta, abrí la puerta con E y subí el escalón. Atendés por la ventana.
- **Alacenas** en los huecos de abajo de la mesada (bahías): guardan mercadería; puertas y
  cajones se abren con E. **Toldos** en el frente; **guirnaldas** solo con un techo puesto.
- Hay cosas que no van juntas (la sombrilla con un techo, el toldo con la carpa): el juego avisa.
- **Logo del puesto** (gratis, Tab en el modo armado → "Elegir logo"): elegí uno de los 6
  diseños, escribí el nombre (hasta 18 letras, Enter aplica) y marcá dónde se ve: costados,
  marquesina, cartel luminoso, los óvalos del kiosco. Mientras escribís, el jugador no se mueve.

## Otros platos
- **Hamburguesa:** E sobre la plancha para prenderla, apoyá una hamburguesa y dale vuelta con
  E antes de que se pase. Se cocina el lado que toca la plancha. Se sirve sola, sin aderezos.
- **Choripán:** cargá carbón (bolsa en la mano y E sobre la parrilla; entran hasta 3 kg) y
  prendela con E. Apoyá un chorizo y dalo vuelta. Tostá el pan de choripán por una cara como
  mínimo, sin quemarlo, y soltá el chorizo cocido encima: se arma el choripán. Va con
  chimichurri o mostaza. El carbón se gasta mientras está prendida: comprá más con Tab.
- **Heladera:** la carne **cruda** se echa a perder si queda tibia (se pone verdosa y el cartel
  avisa). Guardala en la heladera con la puerta cerrada (E la abre y la cierra). Los paquetes de
  carne del proveedor vienen fríos y se calientan si los dejás en el estante. Lo que ya está
  listo (un pancho, un choripán, una hamburguesa cocida de los dos lados) no se pudre.
- **Papas fritas** ([SPEC-029](specs/029-freir.md)): con el pelapapas en la mano, mirá una
  papa apoyada y apretá E 3 veces; con el cuchillo, E 4 veces sobre la pelada y sale una porción.
  Prendé la cuba con E (llega a 180 °C en ~1 minuto), poné la porción en el colador (clic; caben
  4 y podés sumar tandas aunque esté bajado: cada una se fríe a su ritmo y se saca sola), bajalo
  con E y sacalo antes de que se pase (unos 80 s las deja doradas). Agarrá las papas, apuntá
  a una cajita vacía y hacé clic: se arman las papas en cajita ($8, ketchup o mayonesa).
  Solo las piden si tu carrito tiene freidora.
- **Cartel de cerrado:** colgado, no llegan clientes nuevos (los de la fila se quedan). Desde la
  vereda, apuntá al frente del carrito, donde cuelga, y hacé clic (con la mano libre) o E (aunque tengas algo en la mano): lo sacás,
  desaparece y abrís. Para cerrar, lo mismo en ese lugar: lo volvés a colgar. Ojo: recién puesto en
  el modo armado arranca colgado.
- Cada cliente pide un plato del menú; solo piden lo que tu carrito puede cocinar.

## La plaza durante la semana
- **Cada hora tiene su gente** ([SPEC-018](specs/018-rutinas.md)): corredores y gente que va
  al trabajo a la mañana, jubilados en los bancos, oficinistas al mediodía (apurados: tienen
  menos paciencia), familias con chicos a la tarde y grupos de amigos a la noche, con campera.
  Los horarios y quién llega están en `godot/data/agenda.ron`.
- **La semana** ([SPEC-019](specs/019-eventos.md)): la partida arranca un viernes; el día se
  ve al lado de la hora. Sábados y domingos hay **feria** de 10 a 18 (más gente y más
  clientes). Miércoles y domingos **juega el equipo** a las 21: antes hay camisetas, durante
  el partido la plaza se vacía y a las 23 el festejo llena la fila. Aviso a las 7:00.
- **Habituales** ([SPEC-030](specs/030-habituales.md)): si atendés muy bien a alguien, puede
  volver todos los días a la misma hora, con su nombre en el globo, a pedir "lo de siempre".
  Si lo atendés mal, deja de venir. Todavía no se guardan al cerrar el juego.

## Sonido
El juego suena con ambiente que cambia con la hora (pájaros de día, grillos de noche, murmullo
de la plaza) y con cada acción. Los archivos van en `godot/audio/` (`.ogg`) y se declaran en
`godot/data/sonidos.ron`; lista y créditos en `godot/audio/CREDITOS.md`. Sin archivos, el
juego funciona igual, en silencio.
