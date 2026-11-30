# 03 · O orbe que segue o mouse

## O laço de animação: requestAnimationFrame
O navegador chama nossa função ~60 vezes por segundo, logo antes de desenhar a tela. Em cada quadro, calculamos onde o orbe deve estar. Usar isso (e não `setInterval`) mantém a animação sincronizada com o monitor e pausa sozinha quando a janela some.

## Lerp: o segredo do movimento suave
`atual = atual + (alvo - atual) * 0.08`
A cada quadro o orbe anda só 8% do caminho até o mouse. Longe, anda rápido; perto, desacelera. Isso dá a sensação de "peso" e fluidez sem nenhuma biblioteca. Lerp = *linear interpolation*.

## Limite de distância
A posição do mouse é convertida em um número de -1 a 1 em cada eixo (relativo ao centro da tela) e multiplicada por um máximo em pixels. Assim o orbe se inclina pro cursor mas nunca foge da tela.

## O "olho": brilho que acompanha
O brilho da esfera é um gradiente radial cuja posição muda com o mouse. Mover a luz dá a ilusão de 3D sem 3D de verdade.

## O anel de Saturno
O anel é uma elipse inclinada. Para parecer que passa *atrás* e *na frente* da bola, ele é desenhado em duas metades: a de trás numa camada abaixo da esfera e a da frente numa camada acima. O `perspective` + `rotateX/rotateY` inclinam o anel conforme o mouse.

## Desempenho
Só mudamos `transform` (posição/rotação). A placa de vídeo cuida disso, por isso não pesa. Com "reduzir movimento" ligado no Windows, o orbe fica parado.

## No Tauri
No app Windows, esse mesmo código roda dentro do WebView2. O Rust não precisa saber do mouse: a interface cuida sozinha.
