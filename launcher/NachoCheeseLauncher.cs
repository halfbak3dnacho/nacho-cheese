// Play Nacho Cheese - custom launcher for the Nacho Cheese high-tier package
// (Sol theme).
//
// It reads game-dir.txt (and writes it when the game folder is chosen), then
// starts `bin\larp.exe launch` in this package folder. The native launcher
// reads options.ini and user.env and applies the Nacho Cheese high-tier
// defaults (60 fps, 6236 MB stream budget, pipeline wait 8 ms, hitch log
// 50 ms, pad + Xbox prompts); the launcher's Options overlay can change
// frame rate, stream budget, controls/prompts and FSR FG version.
//
// UI is drawn with the Sol palette (charred night, warm cream, queso gold,
// salsa red, jalapeño green). No game files are included; branding changes
// no shader, renderer, profile or gameplay setting.
//
// Built with the .NET Framework csc.exe (C# 5 syntax only), see build.ps1.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;
using System.Globalization;
using System.IO;
using System.Management;
using System.Reflection;
using System.Text;
using System.Windows.Forms;

[assembly: AssemblyTitle("Play Nacho Cheese")]
[assembly: AssemblyDescription("Play Nacho Cheese - high-tier package launcher (Sol theme)")]
[assembly: AssemblyProduct("Nacho Cheese")]
[assembly: AssemblyCompany("Nacho Cheese community package")]
[assembly: AssemblyCopyright("GPL-3.0-or-later")]
[assembly: AssemblyVersion("1.0.0.0")]
[assembly: AssemblyFileVersion("1.0.0.0")]

internal sealed class NachoTheme
{
    public string Id;
    public string Name;
    public bool Light;
    public int Radius;
    public bool OutlinedPlay;
    public Color Background, TitleBar, Panel, Card, Line, Text, Muted, Accent, AccentText, OnAccent, Accent2, Fixed, Live;

    public static readonly NachoTheme[] All = new NachoTheme[]
    {
        new NachoTheme
        {
            Id = "sol", Name = "Sol", Light = false, Radius = 12, OutlinedPlay = false,
            Background = Color.FromArgb(0x1B, 0x15, 0x12), TitleBar = Color.FromArgb(0x17, 0x11, 0x0D),
            Panel = Color.FromArgb(0x22, 0x1A, 0x15), Card = Color.FromArgb(0x2A, 0x20, 0x18),
            Line = Color.FromArgb(0x4A, 0x38, 0x27), Text = Color.FromArgb(0xFF, 0xF3, 0xDC),
            Muted = Color.FromArgb(0xC7, 0xB6, 0x9A), Accent = Color.FromArgb(0xF6, 0xB5, 0x3C), AccentText = Color.FromArgb(0xF6, 0xB5, 0x3C),
            OnAccent = Color.FromArgb(0x1B, 0x15, 0x12), Accent2 = Color.FromArgb(0xE5, 0x48, 0x3F),
            Fixed = Color.FromArgb(0xFF, 0x7A, 0x6E), Live = Color.FromArgb(0x7B, 0xDA, 0x85)
        }
    };

    public static NachoTheme Find(string id)
    {
        if (!string.IsNullOrEmpty(id))
        {
            foreach (NachoTheme t in All)
                if (string.Equals(t.Id, id.Trim(), StringComparison.OrdinalIgnoreCase)) return t;
        }
        return All[0];
    }

}

internal sealed class ProfileRow
{
    public string Label, Value;
    public int Kind; // 0 normal, 1 live, 2 fixed/off
    public ProfileRow(string label, string value, int kind) { Label = label; Value = value; Kind = kind; }
}

internal sealed class QuickItem
{
    public string Id, Label;
    public QuickItem(string id, string label) { Id = id; Label = label; }
}

internal sealed class OptionItem
{
    public string Id, Label, Value;
    public OptionItem(string id, string label, string value) { Id = id; Label = label; Value = value; }
}

internal sealed class ViewState
{
    public NachoTheme Theme;
    public List<ProfileRow> Rows = new List<ProfileRow>();
    public List<QuickItem> Quick = new List<QuickItem>();
    public List<OptionItem> Options = new List<OptionItem>();
    public string PlayLabel = "PLAY";
    public string TaglineSuffix = "ready to play";
    public string StatusLeft = "READY \u00b7 saves in data\\7952987A \u00b7 cache warm";
    public int StatusKind = 1; // 0 accent, 1 live/ready, 2 error/fixed
    public string Overlay = "none"; // none | about | notice
    public string NoticeTitle = "";
    public string NoticeBody = "";
    public bool NoticeError = false;
    public string HoverId = "";
    public string PressedId = "";
}

internal static class LauncherLayout
{
    public const float W = 900f;
    public const float H = 560f;
    public const float TitleH = 36f;
    public static readonly RectangleF Profile = new RectangleF(34f, 185f, 455f, 270f);
    public static readonly RectangleF Play = new RectangleF(513f, 185f, 353f, 116f);
    public static readonly RectangleF Close = new RectangleF(860f, 0f, 40f, 36f);
    public static readonly RectangleF Minimize = new RectangleF(820f, 0f, 40f, 36f);
    public static readonly RectangleF OverlayBack = new RectangleF(746f, 498f, 120f, 36f);
    public static readonly RectangleF NoticePanel = new RectangleF(160f, 168f, 580f, 264f);
    public static readonly RectangleF NoticeOk = new RectangleF(596f, 378f, 112f, 36f);

    public static RectangleF Quick(int index)
    {
        int col = index % 2;
        int row = index / 2;
        float bw = (353f - 8f) / 2f;
        return new RectangleF(513f + col * (bw + 8f), 313f + row * 44f, bw, 36f);
    }

    public static RectangleF Option(int index)
    {
        return new RectangleF(64f, 186f + index * 62f, 772f, 50f);
    }
}

internal static class LauncherRenderer
{
    static readonly Color Transparent = Color.FromArgb(0, 0, 0, 0);

    static Font MakeFont(string family, float size, FontStyle style)
    {
        try { return new Font(family, size, style, GraphicsUnit.Point); }
        catch { return new Font("Segoe UI", size, style, GraphicsUnit.Point); }
    }

    static Font Body(float size) { return MakeFont("Segoe UI", size, FontStyle.Regular); }
    static Font Semi(float size) { return MakeFont("Segoe UI Semibold", size, FontStyle.Regular); }
    static Font Mono(float size, bool bold) { return MakeFont("Consolas", size, bold ? FontStyle.Bold : FontStyle.Regular); }

    static StringFormat Sf(StringAlignment align, bool wrap)
    {
        StringFormat sf = new StringFormat(StringFormat.GenericTypographic);
        sf.Alignment = align;
        sf.LineAlignment = wrap ? StringAlignment.Near : StringAlignment.Center;
        if (wrap)
        {
            sf.FormatFlags = (sf.FormatFlags & ~StringFormatFlags.NoWrap) & ~StringFormatFlags.NoClip;
            sf.Trimming = StringTrimming.None;
        }
        else
        {
            sf.FormatFlags |= StringFormatFlags.NoWrap;
            sf.Trimming = StringTrimming.EllipsisCharacter;
        }
        return sf;
    }

    static void Text(Graphics g, string value, Font font, Color color, RectangleF rect, StringAlignment align)
    {
        using (SolidBrush b = new SolidBrush(color))
        using (StringFormat sf = Sf(align, false))
            g.DrawString(value, font, b, rect, sf);
    }

    static float TextWidth(Graphics g, string value, Font font)
    {
        using (StringFormat sf = Sf(StringAlignment.Near, false))
            return g.MeasureString(value, font, 10000, sf).Width;
    }

    static float SpaceWidth(Graphics g, Font font)
    {
        using (StringFormat sf = Sf(StringAlignment.Near, false))
        {
            float withSpace = g.MeasureString("A A", font, 10000, sf).Width;
            float without = g.MeasureString("AA", font, 10000, sf).Width;
            float w = withSpace - without;
            if (w > 0.2f) return w;
            return Math.Max(1f, font.Size * 0.42f);
        }
    }

    static float DrawSpaced(Graphics g, string value, Font font, Color color, float x, float centerY, float spacing)
    {
        float space = SpaceWidth(g, font);
        using (SolidBrush b = new SolidBrush(color))
        using (StringFormat sf = Sf(StringAlignment.Near, false))
        {
            float cx = x;
            foreach (char ch in value)
            {
                if (ch == ' ')
                {
                    cx += space + spacing;
                    continue;
                }
                string part = ch.ToString();
                float cw = g.MeasureString(part, font, 10000, sf).Width;
                g.DrawString(part, font, b, new RectangleF(cx, centerY - 70f, cw + 8f, 140f), sf);
                cx += cw + spacing;
            }
            return cx - spacing - x;
        }
    }

    static float MeasureSpaced(Graphics g, string value, Font font, float spacing)
    {
        float space = SpaceWidth(g, font);
        using (StringFormat sf = Sf(StringAlignment.Near, false))
        {
            float total = 0f;
            foreach (char ch in value)
                total += (ch == ' ' ? space : g.MeasureString(ch.ToString(), font, 10000, sf).Width) + spacing;
            return Math.Max(0f, total - spacing);
        }
    }

    static GraphicsPath RoundRect(RectangleF r, float radius)
    {
        GraphicsPath p = new GraphicsPath();
        if (radius <= 0.01f) { p.AddRectangle(r); return p; }
        float d = Math.Min(radius * 2f, Math.Min(r.Width, r.Height));
        p.AddArc(r.X, r.Y, d, d, 180f, 90f);
        p.AddArc(r.Right - d, r.Y, d, d, 270f, 90f);
        p.AddArc(r.Right - d, r.Bottom - d, d, d, 0f, 90f);
        p.AddArc(r.X, r.Bottom - d, d, d, 90f, 90f);
        p.CloseFigure();
        return p;
    }

    static Color Blend(Color a, Color b, float amountB)
    {
        return Color.FromArgb(a.A, (int)(a.R + (b.R - a.R) * amountB), (int)(a.G + (b.G - a.G) * amountB), (int)(a.B + (b.B - a.B) * amountB));
    }

    static GraphicsPath ChipPath(RectangleF r)
    {
        float x = r.X, y = r.Y, w = r.Width, h = r.Height;
        GraphicsPath p = new GraphicsPath();
        p.StartFigure();
        p.AddLine(x + 0.50f * w, y + 0.05f * h, x + 0.93f * w, y + 0.85f * h);
        p.AddBezier(x + 0.93f * w, y + 0.85f * h, x + 0.98f * w, y + 0.95f * h, x + 0.94f * w, y + 0.96f * h, x + 0.85f * w, y + 0.96f * h);
        p.AddLine(x + 0.85f * w, y + 0.96f * h, x + 0.15f * w, y + 0.96f * h);
        p.AddBezier(x + 0.15f * w, y + 0.96f * h, x + 0.06f * w, y + 0.96f * h, x + 0.02f * w, y + 0.95f * h, x + 0.07f * w, y + 0.85f * h);
        p.CloseFigure();
        return p;
    }

    static void DrawChip(Graphics g, RectangleF r, NachoTheme t, bool withN)
    {
        using (GraphicsPath cp = ChipPath(r))
        using (SolidBrush accent = new SolidBrush(t.Accent))
        using (SolidBrush facet = new SolidBrush(Color.FromArgb(118, t.Accent2)))
        using (SolidBrush seed = new SolidBrush(Color.FromArgb(78, t.OnAccent)))
        using (Pen edge = new Pen(Color.FromArgb(120, t.Line), Math.Max(1f, r.Width * 0.025f)))
        {
            g.FillPath(accent, cp);
            GraphicsState saved = g.Save();
            g.SetClip(cp);
            PointF[] pts = new PointF[]
            {
                new PointF(r.X + 0.50f * r.Width, r.Y),
                new PointF(r.Right, r.Y),
                new PointF(r.Right, r.Bottom),
                new PointF(r.X + 0.68f * r.Width, r.Bottom)
            };
            g.FillPolygon(facet, pts);
            float s1 = r.Width * 0.085f;
            g.FillEllipse(seed, r.X + 0.30f * r.Width, r.Y + 0.66f * r.Height, s1, s1);
            float s2 = r.Width * 0.06f;
            g.FillEllipse(seed, r.X + 0.61f * r.Width, r.Y + 0.58f * r.Height, s2, s2);
            float s3 = r.Width * 0.05f;
            g.FillEllipse(seed, r.X + 0.47f * r.Width, r.Y + 0.80f * r.Height, s3, s3);
            g.Restore(saved);
            g.DrawPath(edge, cp);
        }
        if (withN)
        {
            using (Font nf = new Font("Segoe UI", r.Height * 0.42f, FontStyle.Bold, GraphicsUnit.Pixel))
            using (SolidBrush nb = new SolidBrush(t.OnAccent))
            using (StringFormat sf = new StringFormat())
            {
                sf.Alignment = StringAlignment.Center;
                sf.LineAlignment = StringAlignment.Center;
                RectangleF nr = new RectangleF(r.X - 2f, r.Y + r.Height * 0.17f, r.Width + 4f, r.Height * 0.82f);
                g.DrawString("N", nf, nb, nr, sf);
            }
        }
    }

    static void DrawGlow(Graphics g, NachoTheme t)
    {
        RectangleF glowRect = new RectangleF(500f, -230f, 640f, 460f);
        using (GraphicsPath gp = new GraphicsPath())
        {
            gp.AddEllipse(glowRect);
            using (PathGradientBrush pgb = new PathGradientBrush(gp))
            {
                pgb.CenterColor = Color.FromArgb(t.Light ? 30 : 34, t.Accent);
                pgb.SurroundColors = new Color[] { Transparent };
                g.FillPath(pgb, gp);
            }
        }
    }

    public static void Render(Graphics g, ViewState s)
    {
        NachoTheme t = s.Theme;
        g.SmoothingMode = SmoothingMode.AntiAlias;
        g.PixelOffsetMode = PixelOffsetMode.HighQuality;
        g.InterpolationMode = InterpolationMode.HighQualityBicubic;
        g.TextRenderingHint = TextRenderingHint.AntiAliasGridFit;

        using (SolidBrush bg = new SolidBrush(t.Background))
            g.FillRectangle(bg, 0f, 0f, LauncherLayout.W, LauncherLayout.H);

        DrawGlow(g, t);
        DrawTitleBar(g, s);
        DrawBrand(g, s);
        DrawProfile(g, s);
        DrawPlay(g, s);
        DrawQuick(g, s);
        DrawStatus(g, s);

        if (s.Overlay == "about") DrawAbout(g, s);
        else if (s.Overlay == "options") DrawOptions(g, s);
        else if (s.Overlay == "notice") DrawNotice(g, s);

        using (Pen edge = new Pen(t.Line, 1f))
            g.DrawRectangle(edge, 0.5f, 0.5f, LauncherLayout.W - 1f, LauncherLayout.H - 1f);
    }

    static void DrawTitleBar(Graphics g, ViewState s)
    {
        NachoTheme t = s.Theme;
        using (SolidBrush bar = new SolidBrush(t.TitleBar))
            g.FillRectangle(bar, 0f, 0f, LauncherLayout.W, LauncherLayout.TitleH);
        using (Pen line = new Pen(t.Line, 1f))
            g.DrawLine(line, 0f, LauncherLayout.TitleH - 0.5f, LauncherLayout.W, LauncherLayout.TitleH - 0.5f);

        DrawChip(g, new RectangleF(18f, 10f, 16f, 16f), t, false);
        using (Font f = Mono(8f, false))
            DrawSpaced(g, "PLAY NACHO CHEESE", f, t.Muted, 44f, 18f, 1.1f);

        bool darkScrim = !t.Light;
        for (int i = 0; i < 2; i++)
        {
            bool close = i == 0;
            RectangleF r = close ? LauncherLayout.Close : LauncherLayout.Minimize;
            string id = close ? "title-close" : "title-min";
            bool hot = s.HoverId == id;
            bool down = s.PressedId == id;
            if (hot || down)
            {
                using (SolidBrush hb = new SolidBrush(close ? Color.FromArgb(down ? 78 : 58, t.Fixed) : Color.FromArgb(down ? 40 : 24, t.Text)))
                using (GraphicsPath hp = RoundRect(new RectangleF(r.X + 5f, r.Y + 5f, r.Width - 10f, r.Height - 10f), 4f))
                    g.FillPath(hb, hp);
            }
            Color glyph = close && hot ? t.Fixed : (hot ? t.Text : t.Muted);
            using (Pen p = new Pen(glyph, 1.6f))
            {
                p.StartCap = LineCap.Round;
                p.EndCap = LineCap.Round;
                if (close)
                {
                    g.DrawLine(p, r.X + 15f, r.Y + 14f, r.X + 25f, r.Y + 22f);
                    g.DrawLine(p, r.X + 25f, r.Y + 14f, r.X + 15f, r.Y + 22f);
                }
                else
                {
                    g.DrawLine(p, r.X + 14f, r.Y + 18f, r.X + 26f, r.Y + 18f);
                }
            }
        }
    }

    static void DrawBrand(Graphics g, ViewState s)
    {
        NachoTheme t = s.Theme;
        DrawChip(g, new RectangleF(34f, 58f, 58f, 58f), t, true);

        using (Font wf = MakeFont("Segoe UI", 35f, FontStyle.Bold))
            DrawSpaced(g, "NACHO CHEESE", wf, t.Text, 108f, 78f, 1.2f);

        using (Font sm = Semi(8.2f))
        {
            string sub = "HIGH-TIER \u00b7 RDNA 4";
            float tw = MeasureSpaced(g, sub, sm, 1.35f);
            RectangleF pill = new RectangleF(109f, 105f, tw + 20f, 19f);
            using (GraphicsPath pp = RoundRect(pill, Math.Min(9.5f, t.Radius * 0.8f)))
            using (SolidBrush ab = new SolidBrush(t.Accent))
                g.FillPath(ab, pp);
            DrawSpaced(g, sub, sm, t.OnAccent, pill.X + 10f, pill.Y + pill.Height / 2f, 1.35f);
        }

        // tagline
        using (Font bold = Semi(9.2f))
        using (Font normal = Body(9.2f))
        using (SolidBrush tb = new SolidBrush(t.Text))
        using (SolidBrush mb = new SolidBrush(t.Muted))
        using (StringFormat sf = Sf(StringAlignment.Near, false))
        {
            float x = 34f;
            float cy = 153f;
            string a = "Play Nacho Cheese";
            g.DrawString(a, bold, tb, new RectangleF(x, cy - 30f, 200f, 60f), sf);
            x += g.MeasureString(a, bold, 10000, sf).Width + 2f;
            string b = "  \u00b7  high-tier  \u00b7  " + s.TaglineSuffix;
            g.DrawString(b, normal, mb, new RectangleF(x, cy - 30f, 760f, 60f), sf);
        }
    }

    static void DrawProfile(Graphics g, ViewState s)
    {
        NachoTheme t = s.Theme;
        RectangleF r = LauncherLayout.Profile;
        using (GraphicsPath p = RoundRect(r, t.Radius))
        using (SolidBrush fill = new SolidBrush(t.Card))
        using (Pen border = new Pen(t.Line, 1f))
        {
            g.FillPath(fill, p);
            g.DrawPath(border, p);
        }

        using (Font head = Mono(7.9f, true))
        using (Font sub = Mono(7.2f, false))
        {
            DrawSpaced(g, "HIGH-TIER PROFILE", head, t.Muted, r.X + 18f, r.Y + 21f, 1.25f);
            Text(g, "NACHO CHEESE \u00b7 DEFAULT", sub, Color.FromArgb(170, t.Muted), new RectangleF(r.X + 260f, r.Y + 11f, r.Width - 278f, 20f), StringAlignment.Far);
        }
        using (Pen sep = new Pen(t.Line, 1f))
            g.DrawLine(sep, r.X + 18f, r.Y + 40f, r.Right - 18f, r.Y + 40f);

        float rowTop = r.Y + 48f;
        float rowH = (r.Height - 48f - 10f) / Math.Max(1, s.Rows.Count);
        using (Font lf = Mono(7.7f, false))
        using (Font vf = Semi(9.1f))
        {
            for (int i = 0; i < s.Rows.Count; i++)
            {
                ProfileRow row = s.Rows[i];
                float cy = rowTop + (i + 0.5f) * rowH;
                Color vc = row.Kind == 1 ? t.Live : (row.Kind == 2 ? t.Fixed : t.Text);
                Text(g, row.Label, lf, t.Muted, new RectangleF(r.X + 18f, cy - 14f, 190f, 28f), StringAlignment.Near);
                Text(g, row.Value, vf, vc, new RectangleF(r.X + 200f, cy - 14f, r.Width - 200f - 18f, 28f), StringAlignment.Far);
                if (i < s.Rows.Count - 1)
                {
                    using (Pen dash = new Pen(Color.FromArgb(120, t.Line), 1f))
                    {
                        dash.DashStyle = DashStyle.Dot;
                        g.DrawLine(dash, r.X + 18f, rowTop + (i + 1) * rowH, r.Right - 18f, rowTop + (i + 1) * rowH);
                    }
                }
            }
        }
    }

    static bool Hot(ViewState s, string id)
    {
        return s.Overlay == "none" && (s.HoverId == id || s.PressedId == id);
    }

    static void DrawPlay(Graphics g, ViewState s)
    {
        NachoTheme t = s.Theme;
        RectangleF r = LauncherLayout.Play;
        bool hot = Hot(s, "play");
        bool down = s.Overlay == "none" && s.PressedId == "play";
        Color fillColor, textColor, borderColor;
        if (t.OutlinedPlay)
        {
            if (hot)
            {
                fillColor = Blend(t.Accent, Color.Black, down ? 0.08f : 0f);
                textColor = t.OnAccent;
                borderColor = fillColor;
            }
            else
            {
                fillColor = Color.FromArgb(14, t.Accent);
                textColor = t.Accent;
                borderColor = t.Accent;
            }
        }
        else
        {
            fillColor = hot ? (t.Light ? Blend(t.Accent, Color.Black, 0.08f) : Blend(t.Accent, Color.White, 0.10f)) : t.Accent;
            textColor = t.OnAccent;
            borderColor = fillColor;
        }

        using (GraphicsPath p = RoundRect(r, t.Radius))
        using (SolidBrush fb = new SolidBrush(fillColor))
        using (Pen bp = new Pen(borderColor, 2f))
        {
            g.FillPath(fb, p);
            g.DrawPath(bp, p);
        }

        bool isPlay = s.PlayLabel == "PLAY";
        if (isPlay)
        {
            using (Font pf = Semi(21.5f))
            using (SolidBrush tb = new SolidBrush(textColor))
            {
                float spacing = 2.6f;
                float tw = MeasureSpaced(g, "PLAY", pf, spacing);
                float triW = 15f, gap = 14f;
                float total = triW + gap + tw;
                float x = r.X + (r.Width - total) / 2f;
                float cy = r.Y + r.Height / 2f;
                PointF[] tri = new PointF[]
                {
                    new PointF(x, cy - 10f), new PointF(x + triW, cy), new PointF(x, cy + 10f)
                };
                g.FillPolygon(tb, tri);
                DrawSpaced(g, "PLAY", pf, textColor, x + triW + gap, cy, spacing);
            }
        }
        else
        {
            using (Font sfnt = Semi(13.5f))
                Text(g, s.PlayLabel, sfnt, textColor, r, StringAlignment.Center);
        }
    }

    static void DrawQuickButton(Graphics g, ViewState s, RectangleF r, string label, string id, bool primary)
    {
        NachoTheme t = s.Theme;
        bool hot = s.Overlay == "none" && (s.HoverId == id || s.PressedId == id);
        bool down = s.Overlay == "none" && s.PressedId == id;
        Color fillColor = t.Card;
        Color textColor = primary ? t.OnAccent : t.Text;
        Color borderColor = t.Line;
        if (hot)
        {
            if (down)
            {
                fillColor = t.Accent;
                textColor = t.OnAccent;
                borderColor = t.Accent;
            }
            else
            {
                fillColor = t.Light ? Blend(t.Card, Color.White, 0.28f) : Blend(t.Card, t.Text, 0.07f);
                textColor = t.Light ? t.Text : t.Accent;
                borderColor = t.Accent;
            }
        }
        using (GraphicsPath p = RoundRect(r, Math.Min(t.Radius, 8f)))
        using (SolidBrush fb = new SolidBrush(fillColor))
        using (Pen bp = new Pen(borderColor, hot ? 1.6f : 1f))
        {
            g.FillPath(fb, p);
            g.DrawPath(bp, p);
        }
        using (Font qf = Semi(8.8f))
        {
            if (id == "theme")
            {
                float tw = TextWidth(g, label, qf);
                float total = 9f + 8f + tw;
                float x = r.X + (r.Width - total) / 2f;
                using (SolidBrush dot = new SolidBrush(hot && !down ? t.Accent : (down ? t.OnAccent : t.Accent)))
                    g.FillEllipse(dot, x, r.Y + r.Height / 2f - 4f, 8f, 8f);
                Text(g, label, qf, textColor, new RectangleF(x + 17f, r.Y, tw + 20f, r.Height), StringAlignment.Near);
            }
            else
            {
                Text(g, label, qf, textColor, r, StringAlignment.Center);
            }
        }
    }

    static void DrawQuick(Graphics g, ViewState s)
    {
        for (int i = 0; i < s.Quick.Count && i < 6; i++)
            DrawQuickButton(g, s, LauncherLayout.Quick(i), s.Quick[i].Label, s.Quick[i].Id, false);
    }

    static void DrawStatus(Graphics g, ViewState s)
    {
        NachoTheme t = s.Theme;
        using (Pen line = new Pen(t.Line, 1f))
            g.DrawLine(line, 34f, 484f, 866f, 484f);

        Color dotColor = s.StatusKind == 1 ? t.Live : (s.StatusKind == 2 ? t.Fixed : t.AccentText);
        using (SolidBrush db = new SolidBrush(dotColor))
            g.FillEllipse(db, 34f, 499f, 8f, 8f);

        using (Font sm = Mono(7.9f, false))
        using (StringFormat sf = Sf(StringAlignment.Near, false))
        {
            string left = s.StatusLeft;
            int cut = left.IndexOf(" \u00b7 ");
            if (cut < 0) cut = left.Length;
            string first = left.Substring(0, cut);
            string rest = cut < left.Length ? left.Substring(cut) : "";
            float x = 49f;
            float cy = 503f;
            using (SolidBrush fb = new SolidBrush(dotColor))
                g.DrawString(first, sm, fb, new RectangleF(x, cy - 20f, 700f, 40f), sf);
            x += g.MeasureString(first, sm, 10000, sf).Width;
            if (rest.Length > 0)
            {
                using (SolidBrush mb = new SolidBrush(t.Muted))
                    g.DrawString(rest, sm, mb, new RectangleF(x, cy - 20f, 700f, 40f), sf);
            }
        }

        using (Font sm = Mono(7.9f, false))
        using (Font tiny = Mono(6.9f, false))
        {
            Text(g, "PLAY NACHO CHEESE \u00b7 SOL", sm, t.Muted, new RectangleF(580f, 493f, 286f, 20f), StringAlignment.Far);
            Text(g, "Nacho Cheese \u00b7 GPL-3.0-or-later", tiny, Color.FromArgb(190, t.Muted), new RectangleF(580f, 518f, 286f, 20f), StringAlignment.Far);
            Text(g, "No game files included \u00b7 not affiliated with Rockstar Games or Take-Two Interactive", tiny, Color.FromArgb(180, t.Muted), new RectangleF(34f, 518f, 540f, 20f), StringAlignment.Near);
        }
    }

    static void DrawBlock(Graphics g, ref float y, string label, string body, NachoTheme t)
    {
        using (Font lf = Mono(7.8f, true))
        using (Font bf = Body(9.2f))
        using (StringFormat sf = Sf(StringAlignment.Near, true))
        using (SolidBrush lb = new SolidBrush(t.AccentText))
        using (SolidBrush tb = new SolidBrush(t.Text))
        {
            DrawSpaced(g, label, lf, t.AccentText, 62f, y + 7f, 1.2f);
            y += 22f;
            SizeF size = g.MeasureString(body, bf, new SizeF(776f, 1000f), sf);
            RectangleF br = new RectangleF(62f, y, 776f, size.Height + 6f);
            g.DrawString(body, bf, tb, br, sf);
            y += size.Height + 20f;
        }
    }

    static void DrawOverlayButton(Graphics g, ViewState s, RectangleF r, string label)
    {
        bool hot = s.HoverId == "overlay-ok" || s.PressedId == "overlay-ok";
        bool down = s.PressedId == "overlay-ok";
        NachoTheme t = s.Theme;
        Color fill = down ? t.Accent : (hot ? Color.FromArgb(20, t.Accent) : t.Card);
        Color text = down ? t.OnAccent : (hot ? t.AccentText : t.Text);
        using (GraphicsPath p = RoundRect(r, Math.Min(t.Radius, 8f)))
        using (SolidBrush fb = new SolidBrush(fill))
        using (Pen bp = new Pen(hot ? t.Accent : t.Line, hot ? 1.6f : 1f))
        {
            g.FillPath(fb, p);
            g.DrawPath(bp, p);
        }
        using (Font f = Semi(9.0f))
            Text(g, label, f, text, r, StringAlignment.Center);
    }

    static void DrawAbout(Graphics g, ViewState s)
    {
        NachoTheme t = s.Theme;
        using (SolidBrush bg = new SolidBrush(t.Background))
            g.FillRectangle(bg, 0f, LauncherLayout.TitleH, LauncherLayout.W, LauncherLayout.H - LauncherLayout.TitleH);
        // short accent rail
        using (SolidBrush rail = new SolidBrush(t.Accent))
            g.FillRectangle(rail, 34f, 58f, 4f, 68f);

        using (Font cap = Mono(7.8f, true))
            DrawSpaced(g, "ABOUT", cap, t.AccentText, 52f, 64f, 1.3f);
        using (Font hf = Semi(21f))
            Text(g, "NACHO CHEESE", hf, t.Text, new RectangleF(52f, 74f, 600f, 38f), StringAlignment.Near);
        using (Font sub = Mono(7.7f, false))
            Text(g, "SOL THEME  \u00b7  HIGH-TIER / RDNA 4", sub, t.Muted, new RectangleF(250f, 86f, 590f, 20f), StringAlignment.Far);
        using (Pen line = new Pen(t.Line, 1f))
            g.DrawLine(line, 62f, 132f, 838f, 132f);

        float y = 148f;
        DrawBlock(g, ref y, "THE LAUNCHER",
            "Play Nacho Cheese starts bin\\larp.exe launch with the default high-tier profile; options.ini and user.env override it. No game files are included. Not affiliated with Rockstar Games or Take-Two Interactive.", t);
        DrawBlock(g, ref y, "ENGINE & CREDITS",
            "Nacho Cheese is a GPL-3.0-or-later fork of community compatibility-layer work; see SOURCE.md and CREDITS.md for upstream attribution. Microsoft Agility SDK and AMD FidelityFX credits apply. Licence details are in LICENSE.", t);
        DrawBlock(g, ref y, "THEME & PRIVACY",
            "Sol uses charred night, warm cream and queso gold. The launcher reads game-dir.txt and makes no network request. Branding changes no shader, renderer, profile or gameplay setting.", t);

        DrawOverlayButton(g, s, LauncherLayout.OverlayBack, "Back");
    }

    static void DrawOptions(Graphics g, ViewState s)
    {
        NachoTheme t = s.Theme;
        using (SolidBrush bg = new SolidBrush(t.Background))
            g.FillRectangle(bg, 0f, LauncherLayout.TitleH, LauncherLayout.W, LauncherLayout.H - LauncherLayout.TitleH);
        using (SolidBrush rail = new SolidBrush(t.Accent))
            g.FillRectangle(rail, 34f, 58f, 4f, 68f);

        using (Font cap = Mono(7.8f, true))
            DrawSpaced(g, "OPTIONS", cap, t.AccentText, 52f, 64f, 1.3f);
        using (Font hf = Semi(21f))
            Text(g, "NACHO CHEESE OPTIONS", hf, t.Text, new RectangleF(52f, 74f, 600f, 38f), StringAlignment.Near);
        using (Font sub = Mono(7.7f, false))
            Text(g, "CLICK A ROW TO CHANGE  \u00b7  SAVED IMMEDIATELY", sub, t.Muted, new RectangleF(380f, 86f, 460f, 20f), StringAlignment.Far);
        using (Pen line = new Pen(t.Line, 1f))
            g.DrawLine(line, 62f, 132f, 838f, 132f);

        using (Font lf = Mono(8.4f, true))
        using (Font vf = Semi(12.5f))
        {
            for (int i = 0; i < s.Options.Count; i++)
            {
                OptionItem item = s.Options[i];
                RectangleF r = LauncherLayout.Option(i);
                string id = "opt" + i;
                bool hot = s.HoverId == id || s.PressedId == id;
                using (GraphicsPath p = RoundRect(r, t.Radius))
                using (SolidBrush fill = new SolidBrush(hot ? t.Accent : t.Card))
                using (Pen border = new Pen(hot ? t.Accent : t.Line, 1f))
                {
                    g.FillPath(fill, p);
                    g.DrawPath(border, p);
                }
                Color lc = hot ? t.OnAccent : t.Text;
                Color vc = hot ? t.OnAccent : t.AccentText;
                Color hc = hot ? t.OnAccent : t.Muted;
                Text(g, item.Label, lf, lc, new RectangleF(r.X + 18f, r.Y, 390f, r.Height), StringAlignment.Near);
                Text(g, item.Value, vf, vc, new RectangleF(r.X + 400f, r.Y, r.Width - 418f, r.Height), StringAlignment.Far);
            }
        }
        using (Font hint = Mono(7.3f, false))
        {
            Text(g, "FRAME RATE: 30 / 40 / 60  \u00b7  CONTROLS: AUTO / XBOX PAD / PLAYSTATION PAD / KEYBOARD + MOUSE", hint, t.Muted, new RectangleF(64f, 446f, 772f, 18f), StringAlignment.Near);
            Text(g, "STREAM BUDGET: USE DEFAULT ON CARDS UNDER 10 GiB \u00b7 EXPLICIT VALUES BYPASS THE AUTO CAP", hint, t.Muted, new RectangleF(64f, 464f, 772f, 18f), StringAlignment.Near);
        }

        DrawOverlayButton(g, s, LauncherLayout.OverlayBack, "Back");
    }

    static void DrawNotice(Graphics g, ViewState s)
    {
        NachoTheme t = s.Theme;
        using (SolidBrush scrim = new SolidBrush(t.Light ? Color.FromArgb(150, 35, 30, 25) : Color.FromArgb(185, 0, 0, 0)))
            g.FillRectangle(scrim, 0f, LauncherLayout.TitleH, LauncherLayout.W, LauncherLayout.H - LauncherLayout.TitleH);

        RectangleF r = LauncherLayout.NoticePanel;
        using (GraphicsPath p = RoundRect(r, t.Radius))
        using (SolidBrush fill = new SolidBrush(t.Panel))
        using (Pen border = new Pen(t.Line, 1f))
        {
            g.FillPath(fill, p);
            g.DrawPath(border, p);
        }
        Color capColor = s.NoticeError ? t.Fixed : t.AccentText;
        using (SolidBrush rail = new SolidBrush(capColor))
            g.FillRectangle(rail, r.X + 28f, r.Y + 26f, 4f, 16f);
        using (Font cap = Mono(7.8f, true))
            DrawSpaced(g, s.NoticeError ? "ERROR" : "NOTICE", cap, capColor, r.X + 42f, r.Y + 34f, 1.4f);
        using (Font hf = Semi(15.5f))
            Text(g, s.NoticeTitle, hf, t.Text, new RectangleF(r.X + 28f, r.Y + 52f, r.Width - 56f, 44f), StringAlignment.Near);
        using (Font bf = Body(9.1f))
        using (StringFormat sf = Sf(StringAlignment.Near, true))
        using (SolidBrush tb = new SolidBrush(t.Text))
        {
            // Keep the body clear of the OK button (y=378): four lines fit and longer text clips.
            RectangleF br = new RectangleF(r.X + 28f, r.Y + 94f, r.Width - 56f, 84f);
            g.DrawString(s.NoticeBody, bf, tb, br, sf);
        }
        DrawOverlayButton(g, s, LauncherLayout.NoticeOk, "OK");
    }
}

internal sealed class LauncherForm : Form
{
    readonly string _root;
    string _gameDir = "";
    bool _packageOk = false;
    string _packageError = "";
    bool _gameReady = false;
    NachoTheme _theme;
    string _overlay = "none";
    string _noticeTitle = "";
    string _noticeBody = "";
    bool _noticeError = false;
    string _hover = "";
    string _pressed = "";
    string _statusOverride = "";
    int _statusKindOverride = -1;
    string _frameRate = "auto";
    string _streamBudget = "auto";
    string _fsrFg = "default";
    string _controlsPreset = "xbox";
    string _controlsDetail = "Xbox pad";
    volatile string _gpuName = "GPU not detected";
    volatile string _gpuTier = "";
    bool _gpuStarted = false;
    System.Windows.Forms.Timer _statusTimer;
    float _scale = 1f;
    bool _dragging = false;
    Point _dragOffset;
    bool _autoPrompted = false;

    public LauncherForm(string root)
    {
        _root = root;
        _theme = NachoTheme.Find("sol");
        _gpuName = "Detecting GPU...";

        AutoScaleMode = AutoScaleMode.None;
        FormBorderStyle = FormBorderStyle.None;
        StartPosition = FormStartPosition.Manual;
        ShowInTaskbar = true;
        Text = "Play Nacho Cheese";
        KeyPreview = true;
        DoubleBuffered = true;
        SetStyle(ControlStyles.AllPaintingInWmPaint | ControlStyles.UserPaint | ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw, true);
        try
        {
            Icon ico = Icon.ExtractAssociatedIcon(Application.ExecutablePath);
            if (ico != null) Icon = ico;
        }
        catch { }

        _statusTimer = new System.Windows.Forms.Timer();
        _statusTimer.Interval = 9000;
        _statusTimer.Tick += delegate
        {
            _statusTimer.Stop();
            _statusOverride = "";
            _statusKindOverride = -1;
            Invalidate();
        };

        LoadState();
    }

    void LoadState()
    {
        _gameDir = Program.ReadGameDir(_root).Trim();
        _gameReady = Program.IsGame(_gameDir);
        EvaluatePackage();
        LoadOptions();
    }

    void LoadOptions()
    {
        _frameRate = Program.ReadOption(_root, "frame_rate", "auto");
        if (_frameRate != "auto" && _frameRate != "30" && _frameRate != "40" && _frameRate != "60") _frameRate = "auto";
        _streamBudget = Program.ReadOption(_root, "stream_budget", "auto");
        _fsrFg = Program.ReadOption(_root, "fsr_fg_version", "default");
        string controls = Program.ReadEffectiveEnv(_root, "LARP_CONTROLS", "pad").ToLowerInvariant();
        string prompts = Program.ReadEffectiveEnv(_root, "LARP_PROMPTS", "xbox").ToLowerInvariant();
        bool ctrlAuto = controls.Length == 0 || controls == "auto";
        bool promptAuto = prompts.Length == 0 || prompts == "auto";
        if (ctrlAuto && promptAuto) _controlsPreset = "auto";
        else if (controls == "pad" && prompts == "xbox") _controlsPreset = "xbox";
        else if (controls == "pad" && prompts == "playstation") _controlsPreset = "playstation";
        else if (controls == "mnk" && (prompts == "keys" || promptAuto)) _controlsPreset = "keyboard";
        else
        {
            _controlsPreset = "custom";
            string c = ctrlAuto ? "Auto controls" : (controls == "pad" ? "Pad" : (controls == "mnk" ? "Keyboard + mouse" : controls));
            string p = promptAuto ? "auto prompts" : (prompts == "playstation" ? "PlayStation prompts" : (prompts == "keys" ? "key prompts" : (prompts == "xbox" ? "Xbox prompts" : prompts)));
            _controlsDetail = c + " \u00b7 " + p;
        }
    }

    string GpuTierLabel()
    {
        if (_gpuTier.Length == 0) return _gpuName;
        return _gpuName + " \u00b7 " + Program.TierShort(_gpuTier);
    }

    string ControlsLabel()
    {
        if (_controlsPreset == "auto") return "Auto (follow device)";
        if (_controlsPreset == "keyboard") return "Keyboard + mouse";
        if (_controlsPreset == "playstation") return "PlayStation pad";
        if (_controlsPreset == "custom") return _controlsDetail;
        return "Xbox pad";
    }

    string FrameRateLabel()
    {
        return _frameRate == "auto" ? "auto (detected)" : _frameRate + " fps";
    }

    string BudgetLabel()
    {
        if (_streamBudget == "auto") return "auto (detected)";
        return _streamBudget == "default" ? "default (auto)" : _streamBudget + " MB";
    }

    bool SaveControls()
    {
        Dictionary<string, string> env = new Dictionary<string, string>();
        if (_controlsPreset == "auto")
        {
            env["LARP_CONTROLS"] = "auto";
            env["LARP_PROMPTS"] = "auto";
        }
        else if (_controlsPreset == "keyboard")
        {
            env["LARP_CONTROLS"] = "mnk";
            env["LARP_PROMPTS"] = "keys";
        }
        else if (_controlsPreset == "playstation")
        {
            env["LARP_CONTROLS"] = "pad";
            env["LARP_PROMPTS"] = "playstation";
        }
        else
        {
            env["LARP_CONTROLS"] = "pad";
            env["LARP_PROMPTS"] = "xbox";
        }
        return Program.WriteUserEnv(_root, env);
    }

    void CycleOption(string id)
    {
        if (id == "opt0")
        {
            string[] values = new string[] { "30", "40", "60" };
            int i = Array.IndexOf(values, _frameRate);
            string next = values[(i + 1) % values.Length];
            if (Program.WriteOption(_root, "frame_rate", next))
            {
                _frameRate = next;
                SetStatus("Saved frame_rate = " + _frameRate + " (options.ini)", 1);
            }
            else
                ShowNotice("Could not save frame rate", "The launcher could not write options.ini in this package folder.", true);
        }
        else if (id == "opt1")
        {
            string[] values = new string[] { "6236", "3977", "2500", "default" };
            int i = Array.IndexOf(values, _streamBudget);
            string next = values[(i + 1) % values.Length];
            if (Program.WriteOption(_root, "stream_budget", next))
            {
                _streamBudget = next;
                SetStatus("Saved stream_budget = " + _streamBudget + " (options.ini)", 1);
            }
            else
                ShowNotice("Could not save stream budget", "The launcher could not write options.ini in this package folder.", true);
        }
        else if (id == "opt2")
        {
            string[] presets = new string[] { "auto", "xbox", "playstation", "keyboard" };
            int i = Array.IndexOf(presets, _controlsPreset);
            string previous = _controlsPreset;
            string previousDetail = _controlsDetail;
            string next = presets[(i + 1) % presets.Length];
            _controlsPreset = next;
            _controlsDetail = ControlsLabel();
            if (!SaveControls())
            {
                _controlsPreset = previous;
                _controlsDetail = previousDetail;
                ShowNotice("Could not save controls", "The launcher could not write user.env in this package folder. Move the package to a writable folder and try again.", true);
            }
            else if (_overlay == "options")
                SetStatus("Saved controls: " + ControlsLabel() + " (user.env)", 1);
        }
        else if (id == "opt3")
        {
            string[] values = new string[] { "default", "3.1" };
            int i = Array.IndexOf(values, _fsrFg);
            string next = values[(i + 1) % values.Length];
            if (Program.WriteOption(_root, "fsr_fg_version", next))
            {
                _fsrFg = next;
                SetStatus("Saved fsr_fg_version = " + _fsrFg + " (options.ini)", 1);
            }
            else
                ShowNotice("Could not save FSR version", "The launcher could not write options.ini in this package folder.", true);
        }
        Invalidate();
    }

    void EvaluatePackage()
    {
        string larpExe = Path.Combine(_root, @"bin\larp.exe");
        if (!File.Exists(larpExe))
        {
            _packageOk = false;
            _packageError = "bin\\larp.exe is missing.\n\nExtract the whole nacho-cheese package again.";
            return;
        }
        if (!File.Exists(Path.Combine(_root, @"bin\fsr\amd_fidelityfx_loader_dx12.dll")) ||
            !File.Exists(Path.Combine(_root, @"bin\D3D12\D3D12Core.dll")))
        {
            _packageOk = false;
            _packageError = "The Agility SDK or FSR files are missing.\n\nExtract the whole nacho-cheese package again.";
            return;
        }
        _packageOk = true;
        _packageError = "";
    }

    protected override void OnLoad(EventArgs e)
    {
        base.OnLoad(e);
        using (Graphics g = CreateGraphics())
        {
            float dpi = 96f;
            try { dpi = g.DpiX; } catch { }
            _scale = Math.Max(1f, dpi / 96f);
        }
        Rectangle wa = Screen.PrimaryScreen.WorkingArea;
        float fit = Math.Min(wa.Width / LauncherLayout.W, wa.Height / LauncherLayout.H);
        if (_scale > fit) _scale = Math.Max(0.65f, fit);
        ClientSize = new Size((int)Math.Round(LauncherLayout.W * _scale), (int)Math.Round(LauncherLayout.H * _scale));
        Location = new Point(wa.Left + (wa.Width - Width) / 2, wa.Top + (wa.Height - Height) / 2);
    }

    protected override void OnShown(EventArgs e)
    {
        base.OnShown(e);
        StartGpuDetection();
        if (!_autoPrompted)
        {
            _autoPrompted = true;
            if (_packageOk && !_gameReady)
            {
                BeginInvoke((MethodInvoker)delegate { PromptForGameDir(); });
            }
        }
    }

    void StartGpuDetection()
    {
        if (_gpuStarted) return;
        _gpuStarted = true;
        // Started from OnShown so the window handle exists before the worker
        // tries to hand the result back to the UI thread. If the handle is
        // gone (or not ready yet), write the field directly and let the next
        // paint read it.
        System.Threading.ThreadPool.QueueUserWorkItem(delegate
        {
            string gpu = Program.DetectGpu();
            string tier = Program.ResolveTier(_root, gpu);
            try
            {
                if (!IsDisposed && IsHandleCreated)
                {
                    BeginInvoke((MethodInvoker)delegate
                    {
                        if (IsDisposed) return;
                        _gpuName = gpu;
                        _gpuTier = tier;
                        Invalidate();
                    });
                }
                else
                {
                    _gpuName = gpu;
                    _gpuTier = tier;
                }
            }
            catch
            {
                _gpuName = gpu;
                _gpuTier = tier;
            }
        });
    }

    protected override void OnFormClosed(FormClosedEventArgs e)
    {
        try { _statusTimer.Stop(); _statusTimer.Dispose(); } catch { }
        base.OnFormClosed(e);
    }

    bool CacheWarm()
    {
        try
        {
            string cache = Path.Combine(_root, "cache");
            return Directory.Exists(cache) && Directory.GetFileSystemEntries(cache).Length > 0;
        }
        catch { return false; }
    }

    string TitleFolder()
    {
        return Program.FindTitleFolder(_root, _gameDir);
    }

    ViewState BuildState()
    {
        ViewState s = new ViewState();
        s.Theme = _theme;
        s.Rows.Add(new ProfileRow("GPU / TIER", GpuTierLabel(), 0));
        s.Rows.Add(new ProfileRow("CONSOLE / RT", "Series X default \u00b7 RT on", 0));
        s.Rows.Add(new ProfileRow("FRAME RATE", FrameRateLabel(), 0));
        s.Rows.Add(new ProfileRow("STREAM BUDGET", BudgetLabel(), 0));
        s.Rows.Add(new ProfileRow("CONTROLS / PROMPTS", ControlsLabel(), 0));
        s.Rows.Add(new ProfileRow("DIAGNOSTICS", "opt-in \u00b7 user.env", 2));
        s.Options.Add(new OptionItem("frame_rate", "FRAME RATE", FrameRateLabel()));
        s.Options.Add(new OptionItem("stream_budget", "STREAM BUDGET", BudgetLabel()));
        s.Options.Add(new OptionItem("controls", "CONTROLS / PROMPTS", ControlsLabel()));
        s.Options.Add(new OptionItem("fsr", "FSR FRAME GENERATION", _fsrFg == "default" ? "default" : _fsrFg));
        s.Quick.Add(new QuickItem("saves", "Saves"));
        s.Quick.Add(new QuickItem("logs", "Open logs"));
        s.Quick.Add(new QuickItem("backup", "Backup"));
        s.Quick.Add(new QuickItem("options", "Options"));
        s.Quick.Add(new QuickItem("folder", "Folder"));
        s.Quick.Add(new QuickItem("about", "About"));

        if (!_packageOk)
        {
            s.PlayLabel = "PLAY";
            s.TaglineSuffix = "package incomplete";
            string first = _packageError.Split('\n')[0];
            s.StatusLeft = "PACKAGE INCOMPLETE \u00b7 " + first;
            s.StatusKind = 2;
        }
        else if (!_gameReady)
        {
            s.PlayLabel = "SELECT GAME FOLDER";
            s.TaglineSuffix = "choose game folder";
            s.StatusLeft = "SETUP NEEDED \u00b7 select the folder containing game_scarlett_master.exe";
            s.StatusKind = 0;
        }
        else
        {
            s.PlayLabel = "PLAY";
            s.TaglineSuffix = "ready to play";
            string folder = TitleFolder();
            string rel = folder.Length > 0 ? ("data\\" + folder) : "data";
            string cache = CacheWarm() ? "cache warm" : "cache not built yet";
            s.StatusLeft = "READY \u00b7 saves in " + rel + " \u00b7 " + cache;
            s.StatusKind = 1;
        }

        if (!string.IsNullOrEmpty(_statusOverride))
        {
            s.StatusLeft = _statusOverride;
            s.StatusKind = _statusKindOverride >= 0 ? _statusKindOverride : 0;
        }
        s.Overlay = _overlay;
        s.NoticeTitle = _noticeTitle;
        s.NoticeBody = _noticeBody;
        s.NoticeError = _noticeError;
        s.HoverId = _hover;
        s.PressedId = _pressed;
        return s;
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        base.OnPaint(e);
        Graphics g = e.Graphics;
        g.ResetTransform();
        g.ScaleTransform(_scale, _scale);
        LauncherRenderer.Render(g, BuildState());
    }

    void SetStatus(string text, int kind)
    {
        _statusOverride = text;
        _statusKindOverride = kind;
        _statusTimer.Stop();
        _statusTimer.Start();
        Invalidate();
    }

    void ShowNotice(string title, string body, bool error)
    {
        _overlay = "notice";
        _noticeTitle = title;
        _noticeBody = body;
        _noticeError = error;
        _hover = "";
        _pressed = "";
        Invalidate();
    }

    void CloseOverlay()
    {
        _overlay = "none";
        _hover = "";
        _pressed = "";
        Invalidate();
    }

    string HitTest(float x, float y)
    {
        PointF p = new PointF(x, y);
        if (LauncherLayout.Close.Contains(p)) return "title-close";
        if (LauncherLayout.Minimize.Contains(p)) return "title-min";
        if (_overlay == "about")
            return LauncherLayout.OverlayBack.Contains(p) ? "overlay-ok" : "";
        if (_overlay == "options")
        {
            if (LauncherLayout.OverlayBack.Contains(p)) return "overlay-ok";
            for (int i = 0; i < 4; i++)
                if (LauncherLayout.Option(i).Contains(p)) return "opt" + i;
            return "";
        }
        if (_overlay == "notice")
            return LauncherLayout.NoticeOk.Contains(p) ? "overlay-ok" : "";
        if (LauncherLayout.Play.Contains(p)) return "play";
        // Keep in sync with the six quick actions in BuildState().
        for (int i = 0; i < 6; i++)
            if (LauncherLayout.Quick(i).Contains(p)) return "q" + i;
        return "";
    }

    string QuickId(string hit)
    {
        if (hit == "q0") return "saves";
        if (hit == "q1") return "logs";
        if (hit == "q2") return "backup";
        if (hit == "q3") return "options";
        if (hit == "q4") return "folder";
        if (hit == "q5") return "about";
        return "";
    }

    string LogicalHit(string hit)
    {
        string q = QuickId(hit);
        return q.Length > 0 ? q : hit;
    }

    protected override void OnMouseMove(MouseEventArgs e)
    {
        base.OnMouseMove(e);
        bool dragging = _dragging && Capture;
        if (dragging && e.Button == MouseButtons.Left)
        {
            Point cp = Cursor.Position;
            Location = new Point(cp.X - _dragOffset.X, cp.Y - _dragOffset.Y);
            return;
        }
        string h = LogicalHit(HitTest(e.X / _scale, e.Y / _scale));
        if (h != _hover)
        {
            _hover = h;
            Cursor = h.Length > 0 ? Cursors.Hand : Cursors.Default;
            Invalidate();
        }
    }

    protected override void OnMouseLeave(EventArgs e)
    {
        base.OnMouseLeave(e);
        if (!_dragging && _hover.Length > 0)
        {
            _hover = "";
            Invalidate();
        }
    }

    protected override void OnMouseDown(MouseEventArgs e)
    {
        base.OnMouseDown(e);
        if (e.Button != MouseButtons.Left) return;
        // A lost mouse-up (for example Alt-Tab mid-drag) must not leave a drag armed.
        if (_dragging) { _dragging = false; Capture = false; }
        float lx = e.X / _scale, ly = e.Y / _scale;
        string hit = HitTest(lx, ly);
        if (hit.Length == 0 || (hit != "title-close" && hit != "title-min" && ly < LauncherLayout.TitleH))
        {
            // Drag by the title bar (outside its two buttons).
            if (ly < LauncherLayout.TitleH)
            {
                _dragging = true;
                _dragOffset = new Point(Cursor.Position.X - Location.X, Cursor.Position.Y - Location.Y);
                Capture = true;
            }
            return;
        }
        _pressed = LogicalHit(hit);
        Invalidate();
    }

    protected override void OnMouseUp(MouseEventArgs e)
    {
        base.OnMouseUp(e);
        if (e.Button != MouseButtons.Left) return;
        if (_dragging)
        {
            _dragging = false;
            Capture = false;
            return;
        }
        if (_pressed.Length == 0) return;
        string was = _pressed;
        string now = LogicalHit(HitTest(e.X / _scale, e.Y / _scale));
        _pressed = "";
        Invalidate();
        if (was == now) Activate(was);
    }

    protected override void OnKeyDown(KeyEventArgs e)
    {
        base.OnKeyDown(e);
        if (e.KeyCode == Keys.Escape)
        {
            if (_overlay != "none") CloseOverlay(); else Close();
            e.Handled = true;
        }
        else if (e.KeyCode == Keys.Enter || e.KeyCode == Keys.Space)
        {
            if (_overlay != "none") CloseOverlay(); else OnPlay();
            e.Handled = true;
        }
    }

    void Activate(string id)
    {
        if (id == "title-close") { Close(); return; }
        if (id == "title-min") { WindowState = FormWindowState.Minimized; _pressed = ""; _hover = ""; Invalidate(); return; }
        if (id == "overlay-ok") { CloseOverlay(); return; }
        if (_overlay == "options" && id.StartsWith("opt")) { CycleOption(id); return; }
        if (_overlay != "none") return;
        if (id == "play") OnPlay();
        else if (id == "saves") OpenSaves();
        else if (id == "logs") OpenLogs();
        else if (id == "backup") DoBackup();
        else if (id == "options") OpenOptions();
        else if (id == "folder") SelectFolder();
        else if (id == "about")
        {
            _overlay = "about";
            _hover = "";
            _pressed = "";
            Invalidate();
        }
    }

    bool PromptForGameDir()
    {
        using (FolderBrowserDialog dlg = new FolderBrowserDialog())
        {
            dlg.Description = "Select the folder that contains game_scarlett_master.exe (your game folder, not the nacho-cheese folder).";
            dlg.ShowNewFolderButton = false;
            if (dlg.ShowDialog(this) != DialogResult.OK) return false;
            string dir = dlg.SelectedPath;
            if (!Program.IsGame(dir))
            {
                ShowNotice("Invalid game folder", "That folder does not contain game_scarlett_master.exe.\n\nPick the folder that holds the game, not the nacho-cheese folder.", true);
                return false;
            }
            _gameDir = dir;
            _gameReady = true;
            Program.WriteGameDir(_root, _gameDir);
            _statusOverride = "";
            _statusKindOverride = -1;
            Invalidate();
            return true;
        }
    }

    void OnPlay()
    {
        if (!_packageOk)
        {
            ShowNotice("Package incomplete", _packageError, true);
            return;
        }
        if (!Program.IsGame(_gameDir))
        {
            if (!PromptForGameDir()) return;
        }
        string error;
        string gpu = _gpuName;
        if (gpu.Length == 0 || gpu == "Detecting GPU..." || gpu == "GPU not detected")
            gpu = Program.CachedGpu();
        string tier = Program.ResolveTier(_root, gpu);
        if (!Program.TryLaunch(_root, _gameDir.TrimEnd('\\'), tier, out error))
        {
            ShowNotice("Could not start the game", error, true);
            return;
        }
        Close();
    }

    void OpenFolder(string path, string what)
    {
        try
        {
            Directory.CreateDirectory(path);
            Process.Start(new ProcessStartInfo("explorer.exe", "\"" + path + "\"") { UseShellExecute = true });
        }
        catch (Exception ex)
        {
            SetStatus("Could not open " + what + ": " + ex.Message, 2);
        }
    }

    void OpenSaves()
    {
        string folder = TitleFolder();
        string path = folder.Length > 0 ? Path.Combine(_root, "data", folder, "saves") : Path.Combine(_root, "data");
        if (!Directory.Exists(path) && folder.Length > 0)
            path = Path.Combine(_root, "data");
        OpenFolder(path, "saves folder");
    }

    void OpenLogs()
    {
        OpenFolder(Path.Combine(_root, "logs"), "logs folder");
    }

    void SelectFolder()
    {
        if (PromptForGameDir()) SetStatus("Game folder saved (game-dir.txt)", 1);
    }

    void OpenOptions()
    {
        _overlay = "options";
        _hover = "";
        _pressed = "";
        Invalidate();
    }

    void DoBackup()
    {
        try
        {
            string folder = TitleFolder();
            if (folder.Length == 0)
            {
                SetStatus("Nothing to back up yet (no saves found)", 0);
                return;
            }
            string src = Path.Combine(_root, "data", folder);
            string saves = Path.Combine(src, "saves");
            string storage = Path.Combine(src, "storage");
            if (!Directory.Exists(saves) && !Directory.Exists(storage))
            {
                SetStatus("Nothing to back up yet (no saves found)", 0);
                return;
            }
            string stamp = DateTime.Now.ToString("yyyyMMdd-HHmmss", CultureInfo.InvariantCulture);
            string rel = Path.Combine("backups", "nacho-backup-" + stamp);
            string destRoot = Path.Combine(_root, rel);
            string destData = Path.Combine(destRoot, "data", folder);
            if (Directory.Exists(saves)) Program.CopyDirectory(saves, Path.Combine(destData, "saves"));
            if (Directory.Exists(storage)) Program.CopyDirectory(storage, Path.Combine(destData, "storage"));
            string settings = Path.Combine(src, "settings.ini");
            if (File.Exists(settings))
            {
                Directory.CreateDirectory(destData);
                File.Copy(settings, Path.Combine(destData, "settings.ini"), true);
            }
            File.WriteAllText(Path.Combine(destRoot, "nacho-backup.txt"),
                "Play Nacho Cheese backup\r\nCreated: " + DateTime.Now.ToString("yyyy-MM-dd HH:mm:ss", CultureInfo.InvariantCulture) +
                "\r\nSource: data\\" + folder + "\r\nCopied: saves, storage, settings.ini (if present)\r\n", new UTF8Encoding(false));
            SetStatus("BACKUP CREATED \u00b7 " + rel, 1);
        }
        catch (Exception ex)
        {
            ShowNotice("Backup failed", "Close the game before making a backup, then try again.\n\n" + ex.Message, true);
        }
    }
}

internal static class Program
{
    internal const string GameExe = "game_scarlett_master.exe";


    [STAThread]
    static void Main(string[] args)
    {
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        if (args != null && args.Length > 0 && args[0] == "--preview")
        {
            string outDir = args.Length > 1 ? args[1] : Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "preview");
            RenderPreviews(outDir);
            return;
        }
        if (args != null && args.Length > 0 && args[0] == "--self-test")
        {
            Environment.ExitCode = SelfTest();
            return;
        }
        try
        {
            string root = AppDomain.CurrentDomain.BaseDirectory.TrimEnd(Path.DirectorySeparatorChar);
            using (LauncherForm form = new LauncherForm(root))
                Application.Run(form);
        }
        catch (Exception ex)
        {
            MessageBox.Show(ex.Message, "Play Nacho Cheese", MessageBoxButtons.OK, MessageBoxIcon.Error);
        }
    }

    internal static int SelfTest()
    {
        string dir = Path.Combine(Path.GetTempPath(), "nacho-cheese-launcher-selftest-" + Guid.NewGuid().ToString("N"));
        try
        {
            Directory.CreateDirectory(dir);
            if (ReadOption(dir, "frame_rate", "60") != "60") return 1;
            if (ReadEffectiveEnv(dir, "LARP_CONTROLS", "pad") != "pad") return 2;
            File.WriteAllText(Path.Combine(dir, "options.ini"),
                "; comment\r\nframe_rate = 30 ; inline\r\nframe_rate = 40\r\nstream_budget = 6236\r\n; keep me\r\n",
                new UTF8Encoding(true));
            if (ReadOption(dir, "frame_rate", "60") != "40") return 3;
            if (ReadOption(dir, "missing", "x") != "x") return 4;
            if (!WriteOption(dir, "frame_rate", "60")) return 5;
            string opt = File.ReadAllText(Path.Combine(dir, "options.ini"));
            if (!opt.Contains("; comment") || !opt.Contains("; keep me") || !opt.Contains("frame_rate = 60")) return 6;
            if (opt.Split(new string[] { "frame_rate =" }, StringSplitOptions.None).Length != 2) return 7;
            if (!WriteOption(dir, "fsr_fg_version", "3.1")) return 8;
            if (ReadOption(dir, "fsr_fg_version", "default") != "3.1") return 9;
            Dictionary<string, string> env = new Dictionary<string, string>();
            env["LARP_CONTROLS"] = "auto";
            env["LARP_PROMPTS"] = "auto";
            if (!WriteUserEnv(dir, env)) return 10;
            string user = File.ReadAllText(Path.Combine(dir, "user.env"));
            if (!user.Contains("# Saved by Play Nacho Cheese launcher")) return 11;
            if (ReadEffectiveEnv(dir, "LARP_CONTROLS", "pad") != "auto") return 12;
            if (ReadEffectiveEnv(dir, "LARP_PROMPTS", "xbox") != "auto") return 13;
            File.WriteAllText(Path.Combine(dir, "user.env"),
                "# keep\r\nLARP_CONTROLS=pad\r\nLARP_PROMPTS=auto\r\nLARP_PROMPTS='playstation'\r\n",
                new UTF8Encoding(true));
            if (ReadEffectiveEnv(dir, "LARP_PROMPTS", "xbox") != "playstation") return 14;
            env["LARP_CONTROLS"] = "mnk";
            env["LARP_PROMPTS"] = "keys";
            if (!WriteUserEnv(dir, env)) return 15;
            user = File.ReadAllText(Path.Combine(dir, "user.env"));
            if (!user.Contains("# keep") || !user.Contains("LARP_CONTROLS=mnk") || !user.Contains("LARP_PROMPTS=keys")) return 16;
            if (user.Split(new string[] { "LARP_PROMPTS=" }, StringSplitOptions.None).Length != 2) return 17;
            if (ReadEffectiveEnv(dir, "LARP_PROMPTS", "xbox") != "keys") return 18;
            File.WriteAllText(Path.Combine(dir, "user.env"), "LARP_CONTROLS=\"pad\"\r\nLARP_PROMPTS=\r\n", new UTF8Encoding(false));
            if (ReadEffectiveEnv(dir, "LARP_CONTROLS", "auto") != "pad") return 19;
            if (ReadEffectiveEnv(dir, "LARP_PROMPTS", "xbox") != "") return 20;
            int igpu = GpuScore("AMD Radeon(TM) Graphics", "PCI\\VEN_1002&DEV_164E", "Advanced Micro Devices, Inc.", 1920, 536870912);
            int dgpu = GpuScore("AMD Radeon RX 9060 XT", "PCI\\VEN_1002&DEV_7590", "Advanced Micro Devices, Inc.", 0, 4293918720);
            int nv = GpuScore("NVIDIA GeForce RTX 5070 Ti Laptop GPU", "PCI\\VEN_10DE&DEV_2C59", "NVIDIA", 0, 4293918720);
            if (dgpu <= igpu) return 21;
            if (nv <= igpu) return 22;
            // GpuScore covers the hybrid adapter choice; the UI-thread hand-off
            // in LauncherForm.StartGpuDetection is not covered by this headless test.
            int vega8 = GpuScore("AMD Radeon(TM) Vega 8 Graphics", "PCI\\VEN_1002&DEV_15D8", "Advanced Micro Devices, Inc.", 1920, 536870912);
            int vega64 = GpuScore("AMD Radeon RX Vega 64", "PCI\\VEN_1002&DEV_687F", "Advanced Micro Devices, Inc.", 0, 4293918720);
            if (vega64 <= vega8) return 23;
            int arc770 = GpuScore("Intel(R) Arc(TM) A770 Graphics", "PCI\\VEN_8086&DEV_56A0", "Intel Corporation", 0, 4293918720);
            int arcIgpu = GpuScore("Intel(R) Arc(TM) Graphics", "PCI\\VEN_8086&DEV_7D55", "Intel Corporation", 1920, 0);
            if (arc770 <= arcIgpu) return 24;
            if (TierForGpu("AMD Radeon RX 9060 XT") != StandardTier) return 25;
            if (TierForGpu("AMD Radeon RX 9070 XT") != HighTier) return 26;
            if (TierForGpu("NVIDIA GeForce RTX 5070 Ti") != HighTier) return 27;
            if (TierForGpu("NVIDIA GeForce RTX 4060") != StandardTier) return 28;
            if (TierForGpu("NVIDIA GeForce RTX 5070 Ti Laptop GPU") != StandardTier) return 29;
            if (TierForGpu("AMD Radeon(TM) Graphics") != StandardTier) return 30;
            Dictionary<string, string> hi = TierEnv(HighTier);
            if (hi["LARP_RESOLUTION"] != "3840x2160" || hi["LARP_UPSCALER_SCALE"] != "0.5") return 31;
            Dictionary<string, string> st = TierEnv(StandardTier);
            if (st["LARP_RESOLUTION"] != "2560x1440" || st["LARP_UPSCALER_SCALE"] != "0.75") return 32;
            File.WriteAllText(Path.Combine(dir, "options.ini"), "tier = standard\r\n");
            string tierErr;
            if (!ApplyTier(dir, StandardTier, out tierErr, "AMD Radeon RX 9060 XT", 16L << 30)) return 33;
            string envText = File.ReadAllText(Path.Combine(dir, "user.env"));
            if (!envText.Contains("LARP_RESOLUTION=2560x1440") || !envText.Contains("LARP_UPSCALER_SCALE=0.75")) return 34;
            File.WriteAllText(Path.Combine(dir, "options.ini"), "tier = high\r\n");
            if (!ApplyTier(dir, HighTier, out tierErr, "AMD Radeon RX 9070 XT", 16L << 30)) return 35;
            envText = File.ReadAllText(Path.Combine(dir, "user.env"));
            if (!envText.Contains("LARP_RESOLUTION=3840x2160") || !envText.Contains("LARP_UPSCALER_SCALE=0.5")) return 36;
            if (TierForGpu("AMD Radeon RX 7900M") != StandardTier) return 37;
            if (TierForGpu("NVIDIA GeForce RTX 4070 Ti SUPER") != HighTier) return 38;
            File.WriteAllText(Path.Combine(dir, "options.ini"), "tier = custom\r\n");
            if (ResolveTier(dir, "AMD Radeon RX 9070 XT") != CustomTier) return 39;
            envText = File.ReadAllText(Path.Combine(dir, "user.env"));
            if (!ApplyTier(dir, CustomTier, out tierErr, "AMD Radeon RX 9070 XT", 16L << 30)) return 40;
            if (File.ReadAllText(Path.Combine(dir, "user.env")) != envText) return 41;
            if (TierForGpu("Some Future GPU") != StandardTier) return 42;
            File.WriteAllText(Path.Combine(dir, "options.ini"), "tier = auto\r\nframe_rate = auto\r\nstream_budget = auto\r\n");
            if (!ApplyTier(dir, StandardTier, out tierErr, "NVIDIA GeForce RTX 4060", 8L << 30)) return 43;
            string lowEnv = File.ReadAllText(Path.Combine(dir, "user.env"));
            if (!lowEnv.Contains("LARP_RESOLUTION=2048x1152") || !lowEnv.Contains("LARP_UPSCALER_SCALE=0.75")) return 44;
            string lowOpt = File.ReadAllText(Path.Combine(dir, "options.ini"));
            if (!lowOpt.Contains("frame_rate = 30") || !lowOpt.Contains("stream_budget = default")) return 45;
            if (IsDesktopClassGpu("AMD Radeon(TM) Graphics")) return 46;
            if (IsDesktopClassGpu("NVIDIA GeForce RTX 5070 Ti Laptop GPU")) return 47;
            if (!IsDesktopClassGpu("AMD Radeon RX 9060 XT")) return 48;
            return 0;
        }
        catch { return 99; }
        finally
        {
            try { Directory.Delete(dir, true); } catch { }
        }
    }

    // ---- launch helpers (read/write game-dir.txt and start bin\larp.exe launch) ----

    // ---- launch contract (kept identical to the original Tiny Nacho launcher) ----

    internal static string ReadGameDir(string root)
    {
        try
        {
            string path = Path.Combine(root, "game-dir.txt");
            if (!File.Exists(path)) return "";
            string text = File.ReadAllText(path).Trim().Trim('"');
            return text;
        }
        catch { return ""; }
    }

    internal static void WriteGameDir(string root, string gameDir)
    {
        try
        {
            File.WriteAllText(Path.Combine(root, "game-dir.txt"), gameDir.TrimEnd('\\') + "\r\n", new UTF8Encoding(false));
        }
        catch { }
    }

    internal static string ReadOption(string root, string key, string fallback)
    {
        try
        {
            string path = Path.Combine(root, "options.ini");
            if (!File.Exists(path)) return fallback;
            string result = fallback;
            bool found = false;
            foreach (string raw in File.ReadAllLines(path))
            {
                string line = raw.TrimStart('\uFEFF');
                int comment = line.IndexOfAny(new char[] { ';', '#' });
                if (comment >= 0) line = line.Substring(0, comment);
                line = line.Trim();
                if (line.Length == 0) continue;
                int eq = line.IndexOf('=');
                if (eq <= 0) continue;
                string k = line.Substring(0, eq).Trim();
                if (!k.Equals(key, StringComparison.OrdinalIgnoreCase)) continue;
                result = line.Substring(eq + 1).Trim().ToLowerInvariant();
                found = true;
            }
            return found ? result : fallback;
        }
        catch { return fallback; }
    }

    internal static bool WriteOption(string root, string key, string value)
    {
        try
        {
            string path = Path.Combine(root, "options.ini");
            List<string> input = File.Exists(path) ? new List<string>(File.ReadAllLines(path)) : new List<string>();
            List<string> output = new List<string>();
            bool replaced = false;
            foreach (string raw in input)
            {
                string line = raw.TrimStart('\uFEFF');
                int comment = line.IndexOfAny(new char[] { ';', '#' });
                if (comment >= 0) line = line.Substring(0, comment);
                int eq = line.IndexOf('=');
                string k = eq > 0 ? line.Substring(0, eq).Trim() : "";
                if (k.Equals(key, StringComparison.OrdinalIgnoreCase))
                {
                    if (!replaced) { output.Add(key + " = " + value); replaced = true; }
                    continue;
                }
                output.Add(raw);
            }
            if (!replaced) output.Add(key + " = " + value);
            File.WriteAllText(path, string.Join("\r\n", output.ToArray()) + "\r\n", new UTF8Encoding(false));
            return true;
        }
        catch { return false; }
    }

    internal static string ReadEffectiveEnv(string root, string key, string launchDefault)
    {
        string value = launchDefault;
        try
        {
            string path = Path.Combine(root, "user.env");
            if (!File.Exists(path)) return value;
            foreach (string raw in File.ReadAllLines(path))
            {
                string line = raw.TrimStart('\uFEFF').Trim();
                if (line.Length == 0 || line.StartsWith("#") || line.StartsWith(";")) continue;
                int eq = line.IndexOf('=');
                if (eq <= 0) continue;
                if (!line.Substring(0, eq).Trim().Equals(key, StringComparison.OrdinalIgnoreCase)) continue;
                string v = line.Substring(eq + 1).Trim();
                if (v.Length >= 2 && ((v[0] == '"' && v[v.Length - 1] == '"') || (v[0] == '\'' && v[v.Length - 1] == '\'')))
                    v = v.Substring(1, v.Length - 2);
                value = v;
            }
        }
        catch { }
        return value;
    }

    internal static bool WriteUserEnv(string root, Dictionary<string, string> values)
    {
        try
        {
            string path = Path.Combine(root, "user.env");
            bool exists = File.Exists(path);
            List<string> lines = exists ? new List<string>(File.ReadAllLines(path)) : new List<string>();
            foreach (KeyValuePair<string, string> kv in values)
            {
                bool replaced = false;
                List<string> output = new List<string>();
                foreach (string raw in lines)
                {
                    string line = raw.TrimStart('\uFEFF').Trim();
                    int eq = line.IndexOf('=');
                    bool entry = line.Length > 0 && !line.StartsWith("#") && !line.StartsWith(";") && eq > 0;
                    string k = entry ? line.Substring(0, eq).Trim() : "";
                    if (entry && k.Equals(kv.Key, StringComparison.OrdinalIgnoreCase))
                    {
                        if (!replaced) { output.Add(kv.Key + "=" + kv.Value); replaced = true; }
                        continue;
                    }
                    output.Add(raw);
                }
                if (!replaced) output.Add(kv.Key + "=" + kv.Value);
                lines = output;
            }
            if (!exists && lines.Count > 0)
                lines.Insert(0, "# Saved by Play Nacho Cheese launcher. NAME=value overrides for larp launch.");
            File.WriteAllText(path, lines.Count > 0 ? string.Join("\r\n", lines.ToArray()) + "\r\n" : "", new UTF8Encoding(false));
            return true;
        }
        catch { return false; }
    }

    internal static bool TryLaunch(string root, string gameDir, string tier, out string error)
    {
        error = "";
        try
        {
            string larpExe = Path.Combine(root, @"bin\larp.exe");
            if (!File.Exists(larpExe))
            {
                error = "bin\\larp.exe is missing.\n\nExtract the whole nacho-cheese package again.";
                return false;
            }
            if (!File.Exists(Path.Combine(root, @"bin\fsr\amd_fidelityfx_loader_dx12.dll")) ||
                !File.Exists(Path.Combine(root, @"bin\D3D12\D3D12Core.dll")))
            {
                error = "The Agility SDK or FSR files are missing.\n\nExtract the whole nacho-cheese package again.";
                return false;
            }
            WriteGameDir(root, gameDir);
            for (int i = 0; i < 3; i++)
            {
                string d = Path.Combine(root, i == 0 ? "data" : (i == 1 ? "cache" : "logs"));
                Directory.CreateDirectory(d);
            }
            CreateShortcut(root);

            // Auto-detected tier writes LARP_RESOLUTION / LARP_UPSCALER /
            // LARP_UPSCALER_SCALE into user.env before launch: High (4K output,
            // FSR Performance 0.5) for GPUs above the 9060 XT class, Standard
            // (1440p output, 1080p source via FSR 0.75) otherwise. options.ini
            // `tier = auto|high|standard|custom` overrides the detection;
            // `custom` leaves user.env's resolution/upscaler keys untouched.
            if (tier.Length == 0) tier = ResolveTier(root, CachedGpu());
            if (!ApplyTier(root, tier, out error)) return false;

            // The native launcher applies the Nacho Cheese defaults and reads
            // options.ini and user.env; no environment is overridden here.
            ProcessStartInfo psi = new ProcessStartInfo();
            psi.FileName = larpExe;
            psi.Arguments = "launch";
            psi.WorkingDirectory = root;
            psi.UseShellExecute = false;
            psi.CreateNoWindow = true;
            Process.Start(psi);
            return true;
        }
        catch (Exception ex)
        {
            error = ex.Message;
            return false;
        }
    }

    internal static bool IsGame(string dir)
    {
        if (string.IsNullOrWhiteSpace(dir)) return false;
        try
        {
            FileInfo f = new FileInfo(Path.Combine(dir, GameExe));
            return f.Exists && f.Length >= (1L << 20);
        }
        catch { return false; }
    }

    static string TitleId(string gameDir)
    {
        try
        {
            string text = File.ReadAllText(Path.Combine(gameDir, "MicrosoftGame.config"));
            int a = text.IndexOf("<TitleId>", StringComparison.Ordinal);
            if (a < 0) return null;
            a += "<TitleId>".Length;
            int b = text.IndexOf("</TitleId>", a, StringComparison.Ordinal);
            if (b < 0) return null;
            string id = text.Substring(a, b - a).Trim();
            if (id.Length != 8) return null;
            foreach (char c in id)
            {
                if (!Uri.IsHexDigit(c)) return null;
            }
            return id.ToUpperInvariant();
        }
        catch { return null; }
    }

    static void CreateShortcut(string root)
    {
        try
        {
            string desktop = Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory);
            string lnk = Path.Combine(desktop, "Play Nacho Cheese.lnk");
            if (File.Exists(lnk)) return;
            Type shellType = Type.GetTypeFromProgID("WScript.Shell");
            if (shellType == null) return;
            object shell = Activator.CreateInstance(shellType);
            object shortcut = shellType.InvokeMember(
                "CreateShortcut", BindingFlags.InvokeMethod, null, shell, new object[] { lnk });
            Type st = shortcut.GetType();
            st.InvokeMember("TargetPath", BindingFlags.SetProperty, null, shortcut,
                new object[] { Application.ExecutablePath });
            st.InvokeMember("WorkingDirectory", BindingFlags.SetProperty, null, shortcut,
                new object[] { root });
            st.InvokeMember("IconLocation", BindingFlags.SetProperty, null, shortcut,
                new object[] { Application.ExecutablePath + ",0" });
            st.InvokeMember("Description", BindingFlags.SetProperty, null, shortcut,
                new object[] { "Play Nacho Cheese (RX 9060 XT high-tier)" });
            st.InvokeMember("Save", BindingFlags.InvokeMethod, null, shortcut, null);
        }
        catch
        {
            // A missing shortcut is not fatal.
        }
    }

    // ---- helpers used by launcher actions and previews ----

    internal static string FindTitleFolder(string root, string gameDir)
    {
        try
        {
            string data = Path.Combine(root, "data");
            if (!Directory.Exists(data)) return "";
            string known = Path.Combine(data, "7952987A");
            if (Directory.Exists(known)) return "7952987A";
            if (IsGame(gameDir))
            {
                string tid = TitleId(gameDir);
                if (tid != null && Directory.Exists(Path.Combine(data, tid))) return tid;
            }
            string[] dirs = Directory.GetDirectories(data);
            foreach (string d in dirs)
            {
                string name = Path.GetFileName(d);
                if (name.Length == 8 && Directory.Exists(Path.Combine(d, "saves"))) return name;
            }
        }
        catch { }
        return "";
    }

    // Score a Win32_VideoController adapter for the GPU / TIER row. Discrete
    // PCI adapters beat integrated display adapters even when the integrated
    // one is driving the panel on a hybrid laptop, where the high-tier build
    // belongs on the discrete GPU.
    internal static int GpuScore(string name, string pnp, string compat, uint resolution, long adapterRam)
    {
        string lower = (name ?? "").ToLowerInvariant();
        int score = 0;
        if ((pnp ?? "").StartsWith("PCI\\VEN_", StringComparison.OrdinalIgnoreCase)) score += 2;
        if ((pnp ?? "").StartsWith("PCI\\VEN_1002", StringComparison.OrdinalIgnoreCase) ||
            (pnp ?? "").StartsWith("PCI\\VEN_10DE", StringComparison.OrdinalIgnoreCase) ||
            (pnp ?? "").StartsWith("PCI\\VEN_8086", StringComparison.OrdinalIgnoreCase)) score += 1;
        bool integrated = lower.Contains("uhd graphics") || lower.Contains("hd graphics") ||
            lower.Contains("iris") || lower.Contains("radeon(tm) graphics") ||
            lower.Contains("radeon graphics") || (lower.Contains("vega") && !lower.Contains("rx vega") &&
            !lower.Contains("vega 56") && !lower.Contains("vega 64")) ||
            lower.Contains("780m") || lower.Contains("760m") || lower.Contains("680m") ||
            lower.Contains("arc(tm) graphics") || lower.Contains("arc graphics");
        bool discrete = lower.Contains("geforce") || lower.Contains("rtx") || lower.Contains("gtx") ||
            lower.Contains("radeon rx") || lower.Contains("radeon pro") ||
            lower.Contains("arc a") || lower.Contains("arc b") ||
            lower.Contains("arc(tm) a") || lower.Contains("arc(tm) b") ||
            lower.Contains("arc pro") || lower.Contains("arc(tm) pro") || lower.Contains("quadro");
        if (discrete) score += 4;
        if (integrated) score -= 4;
        if (adapterRam > (2L << 30)) score += 1;
        if (resolution > 0) score += 1;
        string c = compat ?? "";
        if (c.IndexOf("Advanced Micro Devices", StringComparison.OrdinalIgnoreCase) >= 0 ||
            c.IndexOf("AMD", StringComparison.OrdinalIgnoreCase) >= 0 ||
            c.IndexOf("NVIDIA", StringComparison.OrdinalIgnoreCase) >= 0 ||
            c.IndexOf("Intel", StringComparison.OrdinalIgnoreCase) >= 0)
            score += 1;
        return score;
    }

    internal const string HighTier = "high";
    internal const string StandardTier = "standard";
    internal const string CustomTier = "custom";

    // Graphics tiers for the auto-detected preset. High keeps the current
    // 9060-build settings: 4K output, FSR Performance (0.5 -> 1920x1088
    // internal), RT on, FG off. Standard drops the output to 1440p with a
    // 1080p source (FSR scale 0.75 -> 1920x1080/1088 internal -> 2560x1440),
    // so the render load stays 1080p-class instead of 1440p native.
    // Only desktop cards clearly above the RX 9060 XT 16 GB class get High;
    // laptops, integrated GPUs, unknown names and the 9060 XT itself get
    // Standard. options.ini `tier = high|standard` overrides the detection.
    internal static string TierForGpu(string name)
    {
        string n = (name ?? "").Trim().ToLowerInvariant();
        if (n.Length == 0 || n.Contains("not detected")) return StandardTier;
        if (n.Contains("laptop") || n.Contains("mobile") || n.Contains("notebook") || n.Contains("max-q"))
            return StandardTier;
        // Mobile RDNA parts with an M suffix (RX 7900M, 7800M, 7600M, ...).
        if (System.Text.RegularExpressions.Regex.IsMatch(n, @"\b(rx\s*)?\d{4}m\b")) return StandardTier;
        if (n.Contains("rtx"))
        {
            if (n.Contains("5090") || n.Contains("5080") || n.Contains("5070")) return HighTier;
            if (n.Contains("4090") || n.Contains("4080") || n.Contains("4070 ti")) return HighTier;
            return StandardTier;
        }
        if (n.Contains("radeon") || n.Contains("rx "))
        {
            if (n.Contains("9070") || n.Contains("7900")) return HighTier;
            return StandardTier;
        }
        return StandardTier;
    }

    internal static string ResolveTier(string root, string gpu)
    {
        string chosen = ReadOption(root, "tier", "auto");
        if (chosen == HighTier || chosen == StandardTier || chosen == CustomTier) return chosen;
        return TierForGpu(gpu);
    }

    internal static string TierLabel(string tier)
    {
        if (tier == HighTier) return "High \u00b7 4K FSR Performance";
        if (tier == CustomTier) return "Custom \u00b7 user.env untouched";
        return "Standard \u00b7 1440p (1080p FSR)";
    }

    internal static string TierShort(string tier)
    {
        if (tier == HighTier) return "4K tier";
        if (tier == CustomTier) return "custom tier";
        return "1440p tier";
    }

    internal static Dictionary<string, string> TierEnv(string tier)
    {
        Dictionary<string, string> env = new Dictionary<string, string>();
        env["LARP_RESOLUTION"] = tier == HighTier ? "3840x2160" : "2560x1440";
        env["LARP_UPSCALER"] = "fsr";
        env["LARP_UPSCALER_SCALE"] = tier == HighTier ? "0.5" : "0.75";
        return env;
    }

    internal static bool IsDesktopClassGpu(string name)
    {
        string n = (name ?? "").Trim().ToLowerInvariant();
        if (n.Length == 0 || n.Contains("not detected")) return false;
        if (n.Contains("laptop") || n.Contains("mobile") || n.Contains("notebook") || n.Contains("max-q")) return false;
        if (System.Text.RegularExpressions.Regex.IsMatch(n, @"\b(rx\s*)?\d{4}m\b")) return false;
        if (n.Contains("intel")) return false;
        if (n.Contains("graphics") && !n.Contains("rx ")) return false;
        return n.Contains("rtx") || n.Contains("gtx") || n.Contains("rx ") || n.Contains("radeon pro") || n.Contains("quadro");
    }

    // Dedicated memory of the display adapters in bytes (qwMemorySize; WMI's
    // AdapterRAM is 32-bit and caps at 4 GB). 0 when unknown.
    internal static long GpuMemoryBytes()
    {
        try
        {
            using (Microsoft.Win32.RegistryKey cls = Microsoft.Win32.Registry.LocalMachine.OpenSubKey(@"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}"))
            {
                if (cls == null) return 0;
                long best = 0;
                foreach (string sub in cls.GetSubKeyNames())
                {
                    if (!System.Text.RegularExpressions.Regex.IsMatch(sub, @"^\d{4}$")) continue;
                    using (Microsoft.Win32.RegistryKey k = cls.OpenSubKey(sub))
                    {
                        if (k == null) continue;
                        object v = k.GetValue("HardwareInformation.qwMemorySize");
                        long bytes = 0;
                        if (v is long) bytes = (long)v;
                        else if (v is int) bytes = (long)(uint)(int)v;
                        else if (v is byte[])
                        {
                            byte[] b = (byte[])v;
                            if (b.Length >= 8) bytes = BitConverter.ToInt64(b, 0);
                            else if (b.Length >= 4) bytes = BitConverter.ToUInt32(b, 0);
                        }
                        if (bytes > best) best = bytes;
                    }
                }
                return best;
            }
        }
        catch { return 0; }
    }

    internal static bool ProfileStrong(string tier, string gpu, long vramBytes)
    {
        if (tier == HighTier) return true;
        return IsDesktopClassGpu(gpu) && vramBytes >= (10L * 1024 * 1024 * 1024);
    }

    // Resolution and FSR scale from what we know: High GPUs get 4K (FSR 0.5);
    // desktop cards with 10 GiB+ get 1440p (0.75); everything else one between
    // 1080p and 1440p: 2048x1152 (FSR 0.75, 1536x864 internal).
    internal static Dictionary<string, string> ProfileEnv(string tier, string gpu, long vramBytes)
    {
        Dictionary<string, string> env = new Dictionary<string, string>();
        env["LARP_UPSCALER"] = "fsr";
        if (tier == HighTier)
        {
            env["LARP_RESOLUTION"] = "3840x2160";
            env["LARP_UPSCALER_SCALE"] = "0.5";
        }
        else if (ProfileStrong(StandardTier, gpu, vramBytes))
        {
            env["LARP_RESOLUTION"] = "2560x1440";
            env["LARP_UPSCALER_SCALE"] = "0.75";
        }
        else
        {
            env["LARP_RESOLUTION"] = "2048x1152";
            env["LARP_UPSCALER_SCALE"] = "0.75";
        }
        return env;
    }

    internal static bool ApplyTier(string root, string tier, out string error, string gpu = null, long vramBytes = -1)
    {
        error = "";
        if (gpu == null)
        {
            gpu = CachedGpu();
            if (string.IsNullOrEmpty(gpu)) gpu = DetectGpu();
        }
        long vram = vramBytes >= 0 ? vramBytes : GpuMemoryBytes();
        // tier = custom leaves user.env's own resolution/upscaler keys alone.
        if (tier != CustomTier && !WriteUserEnv(root, ProfileEnv(tier, gpu, vram)))
        {
            error = "The launcher could not write user.env in this package folder.\n\nMove the package to a writable folder and try again.";
            return false;
        }
        // "auto" frame rate and stream budget: resolved once from the detected profile.
        bool strong = ProfileStrong(tier, gpu, vram);
        string fr = (ReadOption(root, "frame_rate", "auto") ?? "auto").Trim().ToLowerInvariant();
        if (fr == "auto") WriteOption(root, "frame_rate", strong ? "60" : "30");
        string sb = (ReadOption(root, "stream_budget", "auto") ?? "auto").Trim().ToLowerInvariant();
        if (sb == "auto") WriteOption(root, "stream_budget", strong ? "6236" : "default");
        WriteOption(root, "applied_tier", tier);
        return true;
    }

    internal static string CachedGpu()
    {
        return CACHED_GPU ?? "";
    }

    internal static string DetectGpu()
    {
        if (!string.IsNullOrEmpty(CACHED_GPU)) return CACHED_GPU;
        string detected = "GPU not detected";
        try
        {
            using (ManagementObjectSearcher searcher = new ManagementObjectSearcher(
                "SELECT Name, AdapterCompatibility, CurrentHorizontalResolution, PNPDeviceID FROM Win32_VideoController"))
            using (ManagementObjectCollection results = searcher.Get())
            {
                string fallback = "";
                string best = "";
                int bestScore = -1;
                foreach (ManagementObject mo in results)
                {
                    using (mo)
                    {
                        string name = Convert.ToString(mo["Name"] ?? "").Trim();
                        if (name.Length == 0) continue;
                        string lower = name.ToLowerInvariant();
                        if (lower.Contains("microsoft basic") || lower.Contains("remote display") ||
                            lower.Contains("indirect display") || lower.Contains("virtual") ||
                            lower.Contains("parsec") || lower.Contains("meta virtual"))
                            continue;
                        if (fallback.Length == 0) fallback = name;
                        string pnp = Convert.ToString(mo["PNPDeviceID"] ?? "");
                        string compat = Convert.ToString(mo["AdapterCompatibility"] ?? "");
                        uint resolution = 0;
                        try
                        {
                            object res = mo["CurrentHorizontalResolution"];
                            if (res != null) resolution = Convert.ToUInt32(res);
                        }
                        catch { }
                        long ram = 0;
                        try
                        {
                            object ramObj = mo["AdapterRAM"];
                            if (ramObj != null) ram = Convert.ToInt64(ramObj);
                        }
                        catch { }
                        int score = GpuScore(name, pnp, compat, resolution, ram);
                        if (score > bestScore) { bestScore = score; best = name; }
                    }
                }
                if (best.Length > 0) detected = best;
                else if (fallback.Length > 0) detected = fallback;
            }
        }
        catch { }
        CACHED_GPU = detected;
        return detected;
    }

    static string CACHED_GPU = "";

    internal static void CopyDirectory(string source, string dest)
    {
        Directory.CreateDirectory(dest);
        foreach (string file in Directory.GetFiles(source))
            File.Copy(file, Path.Combine(dest, Path.GetFileName(file)), true);
        foreach (string dir in Directory.GetDirectories(source))
            CopyDirectory(dir, Path.Combine(dest, Path.GetFileName(dir)));
    }

    // ---- headless preview renderer (--preview <dir>) ----

    static ViewState PreviewState(NachoTheme theme, string scenario)
    {
        ViewState s = new ViewState();
        s.Theme = theme;
        string previewGpu = DetectGpu();
        s.Rows.Add(new ProfileRow("GPU / TIER", previewGpu + " \u00b7 " + TierShort(TierForGpu(previewGpu)), 0));
        s.Rows.Add(new ProfileRow("CONSOLE / RT", "Series X default \u00b7 RT on", 0));
        s.Rows.Add(new ProfileRow("FRAME RATE", "60 fps", 0));
        s.Rows.Add(new ProfileRow("STREAM BUDGET", "6236 MB", 0));
        s.Rows.Add(new ProfileRow("CONTROLS / PROMPTS", "Xbox pad", 0));
        s.Rows.Add(new ProfileRow("DIAGNOSTICS", "opt-in \u00b7 user.env", 2));
        s.Options.Add(new OptionItem("frame_rate", "FRAME RATE", "60 fps"));
        s.Options.Add(new OptionItem("stream_budget", "STREAM BUDGET", "6236 MB"));
        s.Options.Add(new OptionItem("controls", "CONTROLS / PROMPTS", "Xbox pad"));
        s.Options.Add(new OptionItem("fsr", "FSR FRAME GENERATION", "default"));
        s.Quick.Add(new QuickItem("saves", "Saves"));
        s.Quick.Add(new QuickItem("logs", "Open logs"));
        s.Quick.Add(new QuickItem("backup", "Backup"));
        s.Quick.Add(new QuickItem("options", "Options"));
        s.Quick.Add(new QuickItem("folder", "Folder"));
        s.Quick.Add(new QuickItem("about", "About"));
        if (scenario == "setup")
        {
            s.PlayLabel = "SELECT GAME FOLDER";
            s.TaglineSuffix = "choose game folder";
            s.StatusLeft = "SETUP NEEDED \u00b7 select the folder containing game_scarlett_master.exe";
            s.StatusKind = 0;
        }
        else
        {
            s.PlayLabel = "PLAY";
            s.TaglineSuffix = "ready to play";
            s.StatusLeft = "READY \u00b7 saves in data\\7952987A \u00b7 cache warm";
            s.StatusKind = 1;
        }
        if (scenario == "about")
        {
            s.Overlay = "about";
            s.HoverId = "overlay-ok";
        }
        if (scenario == "options")
        {
            s.Overlay = "options";
            s.HoverId = "opt1";
        }
        if (scenario == "notice")
        {
            s.Overlay = "notice";
            s.NoticeError = true;
            s.NoticeTitle = "Could not start the game";
            s.NoticeBody = "The game executable could not be started. Close the game if it is already running, check that the package is in a writable folder, then try PLAY again.\n\nDetails: access to the path was denied (example message for layout testing).";
            s.HoverId = "overlay-ok";
        }
        return s;
    }

    static void RenderOne(string path, NachoTheme theme, string scenario, float scale)
    {
        using (Bitmap bmp = new Bitmap((int)(LauncherLayout.W * scale), (int)(LauncherLayout.H * scale), PixelFormat.Format32bppArgb))
        using (Graphics g = Graphics.FromImage(bmp))
        {
            g.ScaleTransform(scale, scale);
            LauncherRenderer.Render(g, PreviewState(theme, scenario));
            bmp.Save(path, ImageFormat.Png);
        }
    }

    static void RenderPreviews(string outDir)
    {
        Directory.CreateDirectory(outDir);
        foreach (NachoTheme t in NachoTheme.All)
            RenderOne(Path.Combine(outDir, "launcher-" + t.Id + ".png"), t, "main", 2f);
        RenderOne(Path.Combine(outDir, "launcher-sol-about.png"), NachoTheme.Find("sol"), "about", 2f);
        RenderOne(Path.Combine(outDir, "launcher-sol-options.png"), NachoTheme.Find("sol"), "options", 2f);
        RenderOne(Path.Combine(outDir, "launcher-sol-setup.png"), NachoTheme.Find("sol"), "setup", 2f);
        RenderOne(Path.Combine(outDir, "launcher-sol-notice.png"), NachoTheme.Find("sol"), "notice", 2f);
    }
}
