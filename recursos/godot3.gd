extends Node
# Criado pelo TraduTool. Troca os textos que aparecem na tela; pergunta so ao programa, neste PC.
var url = "__URL__"
var pronto = {}
var pedidos = []
var nosso = {}
var visto = {}
var http
var letras
var ocupado = ""
var falhas = {}
var quadro = 0

func _ready():
	pause_mode = Node.PAUSE_MODE_PROCESS
	letras = RegEx.new()
	letras.compile("[A-Za-z\\x{3040}-\\x{30ff}\\x{4e00}-\\x{9fff}]{2}")
	http = HTTPRequest.new()
	http.timeout = 30
	add_child(http)
	http.connect("request_completed", self, "_chegou")

func _process(_d):
	quadro += 1
	if quadro % 3 == 0:
		_olha(get_tree().root)
	if quadro % 3600 == 0:
		visto.clear()
	if ocupado == "" and pedidos.size() > 0:
		ocupado = pedidos.pop_front()
		if http.request(url + "?text=" + ocupado.percent_encode()) != OK:
			ocupado = ""

func _olha(n):
	if n is CanvasItem and not n.visible:
		return
	if n is Label or n is Button:
		_troca(n, "text")
	elif n is RichTextLabel:
		_troca(n, "bbcode_text" if n.bbcode_enabled else "text")
	for f in n.get_children():
		_olha(f)

func _troca(n, campo):
	var t = n.get(campo)
	if t == null or t.length() < 2 or nosso.has(t):
		return
	# alguns jogos guardam so um codigo (MENU_START) e o Godot mostra o texto dele
	var o = tr(t)
	if pronto.has(o):
		if pronto[o] != t:
			n.set(campo, pronto[o])
		return
	# espera o texto parar de mudar: ha jogos que escrevem letra por letra
	var id = n.get_instance_id()
	var agora = OS.get_ticks_msec()
	if not visto.has(id) or visto[id][0] != o:
		visto[id] = [o, agora]
	elif agora - visto[id][1] > 200 and o != ocupado and not (o in pedidos):
		if letras.search(o) == null:
			pronto[o] = o
			nosso[o] = true
		else:
			pedidos.append(o)

func _chegou(_r, codigo, _h, corpo):
	var o = ocupado
	ocupado = ""
	if codigo != 200:
		# o tradutor pode estar carregando: tenta mais duas vezes antes de deixar o original
		falhas[o] = falhas.get(o, 0) + 1
		if falhas[o] < 3:
			visto.clear()
			return
	var t = corpo.get_string_from_utf8() if codigo == 200 else o
	pronto[o] = t
	nosso[t] = true
