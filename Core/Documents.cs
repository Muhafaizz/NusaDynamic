using System.IO.Compression;
using System.Xml;
using System.Xml.Linq;
using System.Text;
using Microsoft.VisualBasic.FileIO;
namespace Nusa;

public static class Documents
{
    const string word = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
    const string excel = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
    const string rel = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";
    static string E(string s) => System.Security.SecurityElement.Escape(XmlConvert.VerifyXmlChars(s))!;
    public static string[][] Read(string path)
    {
        if (new FileInfo(path).Length > 8_000_000)
            throw new IOException("Batas dokumen 8 MB.");
        string ext = Path.GetExtension(path).ToLowerInvariant();
        var data = new List<string[]>();
        int count = 0;
        void Add(string[] row)
        {
            if ((count += row.Sum(x => x.Length) + row.Length) > 400_000 || data.Count >= 10000 || row.Length > 256)
                throw new IOException("Batas 10.000 baris, 256 kolom, 400.000 karakter.");
            data.Add(row);
        }
        if (ext is ".csv" or ".tsv")
        {
            using var p = new TextFieldParser(path, Encoding.UTF8, true) { HasFieldsEnclosedInQuotes = true, TrimWhiteSpace = false };
            p.SetDelimiters(ext == ".csv" ? "," : "\t");
            while (!p.EndOfData)
                Add(p.ReadFields() ?? [""]);
        }
        else if (ext is ".docx" or ".xlsx")
        {
            using var z = ZipFile.OpenRead(path);
            XDocument Load(string name)
            {
                var entry = z.GetEntry(name) ?? throw new IOException("Bagian dokumen tidak tersedia.");
                if (entry.Length > 12_000_000)
                    throw new IOException("Isi dokumen terlalu besar.");
                using var s = entry.Open();
                using var reader = XmlReader.Create(s, new XmlReaderSettings { DtdProcessing = DtdProcessing.Prohibit, XmlResolver = null, MaxCharactersInDocument = 12_000_000 });
                return XDocument.Load(reader);
            }
            if (ext == ".docx")
            {
                XNamespace w = word;
                foreach (var para in Load("word/document.xml").Descendants(w + "p"))
                    Add([string.Concat(para.Descendants(w + "t").Select(t => t.Value))]);
            }
            else
            {
                XNamespace x = excel;
                var shared = z.GetEntry("xl/sharedStrings.xml") == null ? Array.Empty<string>() :
                    Load("xl/sharedStrings.xml").Descendants(x + "si").Select(si => si.Value).ToArray();
                foreach (var row in Load("xl/worksheets/sheet1.xml").Descendants(x + "row"))
                {
                    var cells = new List<string>();
                    foreach (var cell in row.Elements(x + "c"))
                    {
                        int col = 0;
                        foreach (char c in ((string?)cell.Attribute("r") ?? "").TakeWhile(char.IsAsciiLetterUpper))
                        {
                            col = col * 26 + c - 64;
                            if (col > 256)
                                throw new IOException("Maksimal 256 kolom.");
                        }
                        while (cells.Count < col - 1)
                            cells.Add("");
                        var v = cell.Element(x + "v")?.Value ?? "";
                        cells.Add((string?)cell.Attribute("t") switch
                        {
                            "s" => shared[int.Parse(v)],
                            "inlineStr" => cell.Element(x + "is")?.Value ?? "",
                            _ => v
                        });
                    }
                    Add(cells.ToArray());
                }
            }
        }
        else
        foreach (var line in File.ReadLines(path))
            Add([line]);
        if (data.Count == 0)
            Add([""]);
        return data.ToArray();
    }
    static string Column(int n) => n <= 0 ? "" : Column((n - 1) / 26) + (char)('A' + (n - 1) % 26);
    public static void Export(string[][] data, string format, Stream output)
    {
        if (format is "docx" or "xlsx")
        {
            bool doc = format == "docx";
            using var z = new ZipArchive(output, ZipArchiveMode.Create, true);
            void Part(string path, string xml)
            {
                using var w = new StreamWriter(z.CreateEntry(path).Open(), new UTF8Encoding(false));
                w.Write("<?xml version=\"1.0\" encoding=\"UTF-8\"?>" + xml);
            }
            string main = doc ? "word/document.xml" : "xl/workbook.xml";
            string type = doc ? "wordprocessingml.document" : "spreadsheetml.sheet";
            Part("[Content_Types].xml", $"<Types xmlns='http://schemas.openxmlformats.org/package/2006/content-types'><Default Extension='rels' ContentType='application/vnd.openxmlformats-package.relationships+xml'/><Default Extension='xml' ContentType='application/xml'/><Override PartName='/{main}' ContentType='application/vnd.openxmlformats-officedocument.{type}.main+xml'/>" + (doc ? "" : "<Override PartName='/xl/worksheets/sheet1.xml' ContentType='application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml'/>") + "</Types>");
            string Links(string kind, string target) => $"<Relationships xmlns='http://schemas.openxmlformats.org/package/2006/relationships'><Relationship Id='rId1' Type='{rel}{kind}' Target='{target}'/></Relationships>";
            Part("_rels/.rels", Links("officeDocument", main));
            if (doc)
                Part(main, $"<w:document xmlns:w='{word}'><w:body>" + string.Concat(data.Select(row => "<w:p><w:r><w:t xml:space='preserve'>" + E(string.Join("   ", row)) + "</w:t></w:r></w:p>")) + "</w:body></w:document>");
            else
            {
                Part(main, $"<workbook xmlns='{excel}' xmlns:r='{rel.TrimEnd('/')}'><sheets><sheet name='Nusa' sheetId='1' r:id='rId1'/></sheets></workbook>");
                Part("xl/_rels/workbook.xml.rels", Links("worksheet", "worksheets/sheet1.xml"));
                var sb = new StringBuilder($"<worksheet xmlns='{excel}'><sheetData>");
                for (int i = 0; i < data.Length; i++)
                {
                    sb.Append($"<row r='{i + 1}'>");
                    for (int j = 0; j < data[i].Length; j++)
                    {
                        if (data[i][j].Length > 32767)
                            throw new IOException("Teks melebihi batas sel Excel.");
                        sb.Append($"<c r='{Column(j + 1)}{i + 1}' t='inlineStr'><is><t xml:space='preserve'>{E(data[i][j])}</t></is></c>");
                    }
                    sb.Append("</row>");
                }
                Part("xl/worksheets/sheet1.xml", sb.Append("</sheetData></worksheet>").ToString());
            }
            return;
        }
        using var writer = new StreamWriter(output, new UTF8Encoding(format == "csv"), leaveOpen: true);
        string Csv(string v)
        {
            if (v.TrimStart() is ['=' or '+' or '-' or '@', ..])
                v = "'" + v;
            return "\"" + v.Replace("\"", "\"\"") + "\"";
        }
        var lines = data.Select(row => string.Join("\t", row)).ToArray();
        if (format == "svg")
        {
            int width = Math.Max(600, lines.Max(l => l.Length) * 17 + 60);
            writer.Write($"<svg xmlns='http://www.w3.org/2000/svg' width='{width}' height='{lines.Length * 26 + 60}'><rect width='100%' height='100%' fill='white'/><g font-family='sans-serif' font-size='16' xml:space='preserve'>");
            for (int i = 0; i < lines.Length; i++)
                writer.Write($"<text x='25' y='{40 + i * 26}'>{E(lines[i])}</text>");
            writer.Write("</g></svg>");
        }
        else if (format == "csv")
        foreach (var row in data)
            writer.WriteLine(string.Join(",", row.Select(Csv)));
        else if (format == "txt")
        foreach (var line in lines)
            writer.WriteLine(line);
        else
            throw new NotSupportedException();
    }
}
