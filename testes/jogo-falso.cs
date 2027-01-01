// Jogo de mentira para provar a traducao pela tela sem usar jogo de ninguem. Mostra falas em ingles que trocam sozinhas.
// Compilar: C:/Windows/Microsoft.NET/Framework64/v4.0.30319/csc.exe /target:winexe /out:JogoFalso.exe jogo-falso.cs
// Aos 14 e aos 18 segundos aperta F8, so se ele estiver na frente (clique nele antes), e anota em f8.txt se o portugues estava na tela.
using System;
using System.Drawing;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Windows.Forms;

class JogoFalso : Form
{
    delegate bool Cada(IntPtr janela, IntPtr nada);
    [DllImport("user32.dll")] static extern bool EnumWindows(Cada f, IntPtr nada);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr janela);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr janela, StringBuilder nome, int tamanho);
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern void keybd_event(byte tecla, byte codigo, uint modo, UIntPtr extra);

    static readonly string[] Falas =
    {
        "The bridge is closed until morning.",
        "I found this old map in the attic.",
        "Someone left the lamp burning.",
    };
    readonly Label fala = new Label();
    readonly Timer relogio = new Timer { Interval = 500 };
    int passos;

    JogoFalso()
    {
        Text = "Jogo Falso";
        ClientSize = new Size(1000, 560);
        StartPosition = FormStartPosition.CenterScreen;
        BackColor = Color.FromArgb(24, 28, 44);
        fala.Dock = DockStyle.Bottom;
        fala.Height = 170;
        fala.ForeColor = Color.White;
        fala.Font = new Font("Segoe UI", 26);
        fala.TextAlign = ContentAlignment.MiddleCenter;
        fala.Text = Falas[0];
        Controls.Add(fala);
        relogio.Tick += Passa;
        relogio.Start();
    }

    void Passa(object de, EventArgs e)
    {
        passos++;
        if (passos % 20 == 0) fala.Text = Falas[passos / 20 % Falas.Length];
        if (passos == 27) Anota("antes do F8");
        if (passos == 28 || passos == 36) AperteF8();
        if (passos == 32) Anota("depois do F8");
        if (passos == 40) Anota("depois do segundo F8");
    }

    void AperteF8()
    {
        if (GetForegroundWindow() != Handle)
        {
            Anota("F8 nao foi apertado: o jogo nao esta na frente");
            return;
        }
        keybd_event(0x77, 0, 0, UIntPtr.Zero);
        var solta = new Timer { Interval = 120 };
        solta.Tick += (a, b) => { solta.Dispose(); keybd_event(0x77, 0, 2, UIntPtr.Zero); };
        solta.Start();
    }

    static void Anota(string quando)
    {
        bool aparece = false;
        EnumWindows((janela, nada) =>
        {
            var nome = new StringBuilder(64);
            GetClassName(janela, nome, 64);
            if (nome.ToString().StartsWith("TraduTool") && IsWindowVisible(janela)) aparece = true;
            return true;
        }, IntPtr.Zero);
        File.AppendAllText("f8.txt", quando + ": portugues " + (aparece ? "na tela" : "escondido") + "\r\n");
    }

    [STAThread]
    static void Main()
    {
        Directory.SetCurrentDirectory(Path.GetDirectoryName(Application.ExecutablePath));
        Application.Run(new JogoFalso());
    }
}
