# SPEC-020 · Precios y cobro

Estado: **Implementada (etapa 6a)**

## Objetivo

Que el jugador decida cuánto cobra y cobre de verdad: el cliente paga con billetes y hay que
darle el vuelto justo. Cobrar caro deja más plata por venta pero trae menos clientes y peor
fama.

## Requisitos

### Precios
- **REQ-PRE-01** Cada producto con precio (REQ-ECO-03) tiene un **precio de venta** que elige
  el jugador, de a $1, entre la mitad y el doble del de referencia de `productos.ron`.
  Arranca en el de referencia. Se cambia con − y + en la sección "Precios" del panel del
  proveedor (Tab).
- **REQ-PRE-02** El cliente paga el precio de venta y la propina se calcula sobre ese precio
  (REQ-CLI-09).

### Demanda
- **REQ-PRE-03** Al pedir, cada producto del menú pesa `(referencia / precio)²`: a precio de
  referencia todos tienen la misma chance (REQ-CLI-04); el más caro se pide menos.
- **REQ-PRE-04** La llegada de clientes (REQ-CLI-01) se multiplica por el promedio de esos
  pesos en el menú, entre 0,3 y 1,5.
- **REQ-PRE-05** Caro para lo que es: si el precio supera la referencia, el cliente da
  `2 × (precio / referencia − 1)` estrellas menos (hasta 2), con mínimo 1. Barato no suma.

### Cobro y vuelto
- **REQ-PRE-06** El cliente paga con billetes de $5, $10, $20, $50 o $100: 30% justo (sin
  vuelto), 50% con el billete más chico que alcanza y 20% con el siguiente. Si ningún billete
  alcanza, paga con varios de $100.
- **REQ-PRE-07** Si hay vuelto, el cliente se queda en el mostrador ("Pago con $20") y el
  jugador abre la **caja** con V: suma monedas y billetes ($1, $2, $5, $10, $20) y aprieta
  "Dar vuelto". La caja muestra con cuánto pagó y cuánto cuesta, no el vuelto.
- **REQ-PRE-08** Vuelto justo: todo bien. De menos: se queja ("¡Me faltan $3!") y da 1,5
  estrellas menos. De más: la diferencia se pierde. En la caja entra lo pagado menos el vuelto
  dado, más la propina.
- **REQ-PRE-09** Si en 30 s no recibe el vuelto se va sin él: la caja se queda con todo, pero
  da 2 estrellas menos. Mientras espera, el siguiente de la fila no pide.

## Criterios de aceptación

- **CA-PRE-01** Subo el pancho a $15: lo piden menos, llegan menos clientes y dan menos
  estrellas; cada pancho deja $15.
- **CA-PRE-02** Un cliente paga $20 una hamburguesa de $14: con V le doy $5 + $1 y se va
  conforme; la caja sube $14 (más la propina).
- **CA-PRE-03** Le doy $4 de vuelto en vez de $6: se queja y la reputación baja.

## Fuera de alcance

- Gastos fijos (permiso, gas, luz, agua) e inspecciones: decidido que no van.
- Ofertas, combos, precios por hora del día, que la caja se quede sin cambio.
