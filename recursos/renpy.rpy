# Criado pelo TraduTool. O botao "Voltar ao original" tira este arquivo.
init -1400 python in _tradutool:
    import io, os, json, re
    import renpy as _rp
    _cfg = _rp.config if hasattr(_rp, "config") else _rp.renpy.config
    _core = getattr(_rp, "renpy", _rp)
    textos, nomes, menus, soltos = {}, {}, set(), {}
    mostrar, fonte = False, False
    MARCA = u"\u2063"

    def uni(x):
        # no Python 2, str() de texto com acento da erro
        try:
            return x.decode("utf-8") if isinstance(x, bytes) else u"%s" % (x,)
        except Exception:
            return u""

    try:
        with io.open(os.path.join(_cfg.gamedir, "tradutool.json"), "r", encoding="utf-8") as _f:
            _d = json.loads(_f.read())
        textos, nomes, mostrar, fonte = _d["textos"], _d["nomes"], _d["original"], _d["fonte"]
        # o mesmo texto sem os codigos do comeco e do fim: e assim que algumas telas o entregam
        for _o, _t in textos.items():
            if "{" in _o:
                _a = [x.strip() for x in re.split(r"\{[^{}]*\}", _o) if x.strip()]
                _b = [x.strip() for x in re.split(r"\{[^{}]*\}", _t) if x.strip()]
                if len(_a) == 1 and len(_b) == 1 and _a[0] not in textos:
                    soltos[_a[0]] = _b[0]
    except Exception:
        pass

    def fala(s):
        try:
            t = textos.get(s)
            if t is None:
                return s
            if mostrar and s not in menus and t != s:
                o = re.sub(r"\{[^{}]*\}", "", s).strip()
                if o and o != re.sub(r"\{[^{}]*\}", "", t).strip():
                    t = t + u"\n{size=-10}{alpha=0.65}" + MARCA + o + u"{/alpha}{/size}"
            return t
        except Exception:
            return s

    def tela(s):
        try:
            if MARCA in s:
                return s.replace(MARCA, u"")
            n = s.strip()
            if len(n) < 2:
                return s
            t = nomes.get(n) or textos.get(n) or soltos.get(n)
            return textos.get(s) or (s.replace(n, t) if t else s)
        except Exception:
            return s

    def nossos():
        # as falas do idioma de origem: as pastas "tl" sao traducoes que o jogo ja traz
        for n in list(_core.game.script.namemap.values()):
            a = uni(getattr(n, "filename", "")).replace("\\", "/")
            if "/tl/" in a or a.startswith("tl/") or "renpy/common" in a:
                continue
            yield n, [k.__name__ for k in type(n).__mro__]

    def extrair(destino):
        import ast
        falas, telas, pers = [], [], []
        for n, c in nossos():
            if "Say" in c and n.what:
                falas.append(n.what)
                m = re.match(r"^\s*u?([\"'])([^\"'\[{]{2,40})\1\s*$", uni(getattr(n, "who", None) or ""))
                if m and m.group(2) not in pers:
                    pers.append(m.group(2))
            elif "Menu" in c:
                falas.extend([i[0] for i in n.items if i[0]])
            # textos soltos: show text "...", avisos e perguntas feitos em Python
            aspas = r"\s*(u?\"(?:[^\"\\]|\\.)*\"|u?'(?:[^'\\]|\\.)*')"
            if "Show" in c or "Scene" in c:
                x = " ".join([uni(i) for i in (n.imspec[0] if getattr(n, "imspec", None) else ())])
                achou = re.findall(r"^text\s+_{0,2}\s*\(?" + aspas, x)
            else:
                x = getattr(getattr(n, "code", None), "source", None)
                achou = re.findall(r"(?:\b_{1,2}\(|renpy\.(?:input|notify)\(|renpy\.say\([^,()]+,)" + aspas, x) if hasattr(x, "lower") else []
            for x in achou:
                try:
                    telas.append(ast.literal_eval(x))
                except Exception:
                    pass
        def anda(no, fundo=0):
            if fundo > 60:
                return
            if type(no).__name__ == "SLDisplayable":
                for e in (getattr(no, "positional", None) or []):
                    m = re.match(r"^\s*(?:_|__)?\(?\s*(u?[\"'].*[\"'])\s*\)?\s*$", uni(e), re.S)
                    if m:
                        try:
                            v = ast.literal_eval(m.group(1))
                            if re.search(r"[^\W\d_]{2}", v, re.U) and not re.match(r"^[a-z0-9]*_[a-z0-9_]*$", v) and not re.search(r"\.(png|jpe?g|webp|ogg|mp3|ttf|otf|webm)$|^[#/]|/", v):
                                telas.append(v)
                        except Exception:
                            pass
            for f in (getattr(no, "children", None) or []):
                anda(f, fundo + 1)
            for f in (getattr(no, "entries", None) or []):
                if isinstance(f, tuple):
                    anda(f[-1], fundo + 1)
        for t in list(_core.display.screen.screens.values()):
            try:
                a = getattr(t, "ast", None)
                l = getattr(a, "location", None)
                if a is not None and not (l and re.search(r"(^|[/\\])(renpy|common)[/\\]|^_|0\d\w+\.rpym?c?$", uni(l[0]))):
                    anda(a)
            except Exception:
                pass
        import store
        for v in list(vars(store).values()):
            if type(v).__name__ in ("ADVCharacter", "NVLCharacter"):
                x = getattr(v, "name", None)
                if x and not callable(x):
                    x = re.sub(r"\{[^{}]*\}", "", uni(x)).strip()
                    if x and "[" not in x:
                        pers.append(x)
        try:
            idiomas = [uni(x) for x in _core.translation.known_languages()]
        except Exception:
            idiomas = []
        with io.open(destino + ".tmp", "w", encoding="utf-8") as f:
            t = json.dumps({"falas": falas, "telas": telas, "nomes": pers, "idiomas": idiomas}, ensure_ascii=False)
            f.write(t if not isinstance(t, bytes) else t.decode("utf-8"))
        os.rename(destino + ".tmp", destino)

    PRECISA = u"\u00e1\u00e0\u00e2\u00e3\u00e7\u00e9\u00ea\u00ed\u00f3\u00f4\u00f5\u00fa\u00c1\u00c0\u00c2\u00c3\u00c7\u00c9\u00ca\u00cd\u00d3\u00d4\u00d5\u00da"

    def faltam(b):
        # le a tabela de letras da fonte e devolve as nossas que ela nao tem (ou tem vazias)
        import struct
        u16 = lambda o: struct.unpack(">H", b[o:o + 2])[0]
        u32 = lambda o: struct.unpack(">I", b[o:o + 4])[0]
        t = {}
        for i in range(u16(4)):
            t[bytes(b[12 + i * 16:16 + i * 16])] = u32(20 + i * 16)
        c, tem = t[b"cmap"], {}
        for i in range(u16(c + 2)):
            p, e, o = u16(c + 4 + i * 8), u16(c + 6 + i * 8), c + u32(c + 8 + i * 8)
            if not (p == 0 or (p == 3 and e in (1, 10))):
                continue
            fm = u16(o)
            for q in PRECISA:
                n, g = ord(q), 0
                if fm == 4:
                    k = u16(o + 6) // 2
                    for j in range(k):
                        if n <= u16(o + 14 + j * 2):
                            ini = u16(o + 16 + k * 2 + j * 2)
                            if n >= ini:
                                d, ro = u16(o + 16 + k * 4 + j * 2), o + 16 + k * 6 + j * 2
                                r = u16(ro)
                                g = (n + d) & 65535 if r == 0 else u16(ro + r + (n - ini) * 2)
                            break
                elif fm == 12:
                    for j in range(u32(o + 12)):
                        x, z = u32(o + 16 + j * 12), u32(o + 20 + j * 12)
                        if x <= n <= z:
                            g = u32(o + 24 + j * 12) + n - x
                            break
                if g:
                    tem[q] = g
        if b"loca" in t and b"head" in t:
            l, w = t[b"loca"], (4 if u16(t[b"head"] + 50) else 2)
            le = u32 if w == 4 else u16
            for q in list(tem):
                if le(l + tem[q] * w) == le(l + tem[q] * w + w):
                    del tem[q]
        return [q for q in PRECISA if q not in tem]

    class Letras(dict):
        # mantem a fonte do jogo e busca em outra so as letras que faltam nela
        visto = {}
        def get(self, k, d=None):
            r = dict.get(self, k, d)
            if not hasattr(r, "lower") or not r.lower().endswith((".ttf", ".otf")):
                return r
            if r not in Letras.visto:
                v = r
                try:
                    try:
                        f = _core.loader.load(r)
                    except Exception:
                        f = _core.loader.load("fonts/" + r)
                    n = faltam(f.read())
                    f.close()
                    if n:
                        v = _core.text.font.FontGroup()
                        for q in n:
                            v.add("DejaVuSans.ttf", q, q)
                        v.add(r, None, None)
                except Exception:
                    v = r
                Letras.visto[r] = v
            return Letras.visto[r]

init 1400 python in _tradutool:
    if os.environ.get("TRADUTOOL_EXTRAIR"):
        try:
            extrair(os.environ["TRADUTOOL_EXTRAIR"])
        except Exception as _e:
            with io.open(os.environ["TRADUTOOL_EXTRAIR"] + ".erro", "w", encoding="utf-8") as _f:
                _f.write(u"%r" % (_e,))
        os._exit(0)
    if textos:
        if mostrar:
            try:
                for _n, _c in nossos():
                    if "Menu" in _c:
                        menus.update([_i[0] for _i in _n.items if _i[0]])
            except Exception:
                pass
        if fonte:
            _cfg.font_name_map = Letras(_cfg.font_name_map)
        _fa = _cfg.say_menu_text_filter
        _cfg.say_menu_text_filter = (lambda s, a=_fa: fala(a(s) if a and s not in textos else s))
        try:
            _tr = _core.translation.translate_string
            def _nova(s, *a, **k):
                r = _tr(s, *a, **k)
                return textos.get(s, r) if r == s else r
            _core.translation.translate_string = _nova
        except Exception:
            pass
        _ta = getattr(_cfg, "replace_text", None)
        _cfg.replace_text = (lambda s, a=_ta: (a(tela(s)) if a else tela(s)))
