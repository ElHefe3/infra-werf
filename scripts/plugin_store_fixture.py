"""A loopback HTTPS plugin store for the plugin-store suite (T085-T086).

Like plugin_https_fixture.py: a throwaway CA trusted only by the InfraWerf
process the test starts (ATLAS_PLUGIN_TEST_CA), serving from 127.0.0.1
only. It serves signed catalogs built from the example plugins with the
fixed TEST keys of plugin_archive_fixtures.py, which sign nothing else:

  /first/      the "built-in" catalog (author key): Host basics 1.0.0, then
               1.1.0 after the line "advance" on stdin
  /third/      a catalog the owner adds (other key): Homelab map 1.0.0 and
               Host basics 1.2.0
  /bad-hash/   signed, but lists Host basics with another archive SHA-256
  /bad-manifest/ signed, but lists Host basics with a command it lacks
  /bad-sig/    a catalog whose signature belongs to other content

Prints one JSON line ({"port", "ca", "author", "other"}), then reads stdin:
"advance" switches /first/, end of input stops and writes requests.json.
"""
import base64, datetime, hashlib, io, ipaddress, json, pathlib, ssl, sys, threading, zipfile
import http.server
from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.x509.oid import NameOID

directory = pathlib.Path(sys.argv[1])
directory.mkdir(parents=True, exist_ok=False)
root = pathlib.Path(__file__).resolve().parent.parent
fixtures = root / "crates/atlas-core/tests/fixtures/plugin-archives"
now = datetime.datetime.now(datetime.timezone.utc)


def name(text):
    return x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, text)])


ca_key = ec.generate_private_key(ec.SECP256R1())
ca = (x509.CertificateBuilder().subject_name(name("InfraWerf test CA")).issuer_name(name("InfraWerf test CA"))
      .public_key(ca_key.public_key()).serial_number(x509.random_serial_number())
      .not_valid_before(now - datetime.timedelta(minutes=5)).not_valid_after(now + datetime.timedelta(hours=2))
      .add_extension(x509.BasicConstraints(ca=True, path_length=0), critical=True)
      .add_extension(x509.KeyUsage(digital_signature=True, key_cert_sign=True, crl_sign=True, content_commitment=False, key_encipherment=False, data_encipherment=False, key_agreement=False, encipher_only=False, decipher_only=False), critical=True)
      .sign(ca_key, hashes.SHA256()))
key = ec.generate_private_key(ec.SECP256R1())
leaf = (x509.CertificateBuilder().subject_name(name("127.0.0.1")).issuer_name(ca.subject)
        .public_key(key.public_key()).serial_number(x509.random_serial_number())
        .not_valid_before(now - datetime.timedelta(minutes=5)).not_valid_after(now + datetime.timedelta(hours=2))
        .add_extension(x509.SubjectAlternativeName([x509.IPAddress(ipaddress.ip_address("127.0.0.1"))]), critical=False)
        .add_extension(x509.ExtendedKeyUsage([x509.oid.ExtendedKeyUsageOID.SERVER_AUTH]), critical=False)
        .sign(ca_key, hashes.SHA256()))
(directory / "ca.pem").write_bytes(ca.public_bytes(serialization.Encoding.PEM))
(directory / "leaf.pem").write_bytes(leaf.public_bytes(serialization.Encoding.PEM))
(directory / "leaf.key").write_bytes(key.private_bytes(serialization.Encoding.PEM, serialization.PrivateFormat.PKCS8, serialization.NoEncryption()))


# minisign, as plugin_archive_fixtures.py: the same fixed TEST keys.
def minisign_key(seed):
    private = Ed25519PrivateKey.from_private_bytes(hashlib.sha256(seed).digest())
    public = private.public_key().public_bytes(serialization.Encoding.Raw, serialization.PublicFormat.Raw)
    key_id = hashlib.sha256(public).digest()[:8]
    text = base64.b64encode(b"Ed" + key_id + public).decode()
    return private, key_id, text


def sign(signer, data, file):
    private, key_id, _ = signer
    signature = private.sign(hashlib.blake2b(data, digest_size=64).digest())
    trusted = f"timestamp:1795392000\tfile:{file}\thashed"
    return (f"untrusted comment: signature from InfraWerf TEST key\n"
            f"{base64.b64encode(b'ED' + key_id + signature).decode()}\n"
            f"trusted comment: {trusted}\n"
            f"{base64.b64encode(private.sign(signature + trusted.encode())).decode()}\n").encode()


author = minisign_key(b"infrawerf test author key; signs nothing real")
other = minisign_key(b"another infrawerf test key")
key_text = lambda signer: signer[1][::-1].hex().upper()
(directory / "author.pub").write_text(f"untrusted comment: minisign public key {key_text(author)}\n{author[2]}\n", newline="\n")
(directory / "other.pub").write_text(f"untrusted comment: minisign public key {key_text(other)}\n{other[2]}\n", newline="\n")

files = {}  # path -> bytes


def plugin_zip(example, version):
    manifest = json.loads((root / "examples" / example / "infrawerf-plugin.json").read_bytes())
    manifest["version"] = version
    manifest_bytes = json.dumps(manifest, indent=2).encode()
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w", zipfile.ZIP_DEFLATED) as archive:
        for entry, data in [("infrawerf-plugin.json", manifest_bytes), ("README.md", f"# {manifest['name']} {version}\n".encode())]:
            info = zipfile.ZipInfo(entry, (2026, 12, 6, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            archive.writestr(info, data)
    return manifest, manifest_bytes, buffer.getvalue()


def publish(path, manifest, manifest_bytes, data, signer):
    files[path] = data
    files[path + ".minisig"] = sign(signer, data, path.rsplit("/", 1)[-1])
    return {
        "id": manifest["id"], "name": manifest["name"], "description": manifest.get("description", ""),
        "version": manifest["version"], "api_version": manifest["api_version"],
        "author": manifest.get("author", ""), "license": manifest.get("license", ""),
        "capabilities": manifest["capabilities"],
        "commands": [{"id": c["id"], "argv": c["command"]["argv"]} for c in manifest["contributions"] if c.get("command")],
        "archive": None, "archive_sha256": hashlib.sha256(data).hexdigest(),
        "manifest_sha256": hashlib.sha256(manifest_bytes).hexdigest(), "key_id": key_text(signer),
    }


def catalog(title, entries):
    return (json.dumps({"catalog_version": 1, "name": title, "plugins": entries}, indent=2) + "\n").encode()


entries = {}
entries["basics-1.0.0"] = publish("/a/host-basics-1.0.0.zip", *plugin_zip("host-basics", "1.0.0"), author)
entries["basics-1.1.0"] = publish("/a/host-basics-1.1.0.zip", *plugin_zip("host-basics", "1.1.0"), author)
entries["basics-1.2.0-other"] = publish("/b/host-basics-1.2.0.zip", *plugin_zip("host-basics", "1.2.0"), other)
entries["map-1.0.0-other"] = publish("/b/homelab-map-1.0.0.zip", *plugin_zip("homelab-map", "1.0.0"), other)
port_holder = {}


def with_address(entry):
    return {**entry, "archive": f"https://127.0.0.1:{port_holder['port']}{entry['_path']}"}


for key_name, entry in entries.items():
    entry["_path"] = {"basics-1.0.0": "/a/host-basics-1.0.0.zip", "basics-1.1.0": "/a/host-basics-1.1.0.zip",
                      "basics-1.2.0-other": "/b/host-basics-1.2.0.zip", "map-1.0.0-other": "/b/homelab-map-1.0.0.zip"}[key_name]
state = {"first": "basics-1.0.0"}
requests = []


def strip(entry):
    return {k: v for k, v in with_address(entry).items() if k != "_path"}


def catalogs():
    first = catalog("Test first-party plugins", [strip(entries[state["first"]])])
    third = catalog("A third-party catalog", sorted([strip(entries["map-1.0.0-other"]), strip(entries["basics-1.2.0-other"])], key=lambda e: e["id"]))
    bad_hash = dict(strip(entries["basics-1.0.0"]), archive_sha256="0" * 64)
    bad_manifest = strip(entries["basics-1.0.0"])
    bad_manifest["commands"] = bad_manifest["commands"] + [{"id": "extra", "argv": ["id"]}]
    out = {
        "/first/index.json": (first, sign(author, first, "index.json")),
        "/third/index.json": (third, sign(other, third, "index.json")),
        "/bad-hash/index.json": (catalog("Bad hash", [bad_hash]), None),
        "/bad-manifest/index.json": (catalog("Bad manifest", [bad_manifest]), None),
    }
    for path in ("/bad-hash/index.json", "/bad-manifest/index.json"):
        body = out[path][0]
        out[path] = (body, sign(author, body, "index.json"))
    # Signed for other content: the signature does not match what is served.
    out["/bad-sig/index.json"] = (first.replace(b"Test first-party plugins", b"Changed after signing"), sign(author, first, "index.json"))
    served = {}
    for path, (body, signature) in out.items():
        served[path] = body
        served[path + ".minisig"] = signature
    return served


class Handler(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_GET(self):
        requests.append(self.path)
        body = catalogs().get(self.path) or files.get(self.path)
        if body is None:
            self.send_response(404)
            self.end_headers()
            return
        self.send_response(200)
        self.send_header("Content-Type", "application/octet-stream")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
port_holder["port"] = server.server_address[1]
context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
context.load_cert_chain(directory / "leaf.pem", directory / "leaf.key")
server.socket = context.wrap_socket(server.socket, server_side=True)
threading.Thread(target=server.serve_forever, daemon=True).start()
print(json.dumps({"port": port_holder["port"], "ca": str(directory / "ca.pem"), "author": str(directory / "author.pub"), "other": str(directory / "other.pub")}), flush=True)
for line in sys.stdin:
    if line.strip() == "advance":
        state["first"] = "basics-1.1.0"
        print(json.dumps({"advanced": True}), flush=True)
(directory / "requests.json").write_text(json.dumps(requests))
server.shutdown()
