"use client";

import TablePlugin from "@matdata/yasgui-table-plugin";
import Yasqe from "@matdata/yasqe";
import Yasr from "@matdata/yasr";
import { useEffect, useRef } from "react";

import "@matdata/yasqe/build/yasqe.min.css";
import "@matdata/yasr/build/yasr.min.css";
import "@matdata/yasgui-table-plugin/dist/yasgui-table-plugin.min.css";
import { create_rdf_fusion_client, init } from "@/pkg/geordf_fusion_wasm";

Yasr.registerPlugin("Table", TablePlugin);

const CLIENT_URL =
	"https://webgis.geoinformation.dev/rdf-fusion/digital_twin/parquet/";

let clientPromise: ReturnType<typeof create_rdf_fusion_client> | null = null;

async function getRdfFusionClient() {
	if (!clientPromise) {
		await init();
		clientPromise = create_rdf_fusion_client(CLIENT_URL);
	}
	return clientPromise;
}

const DEFAULT_QUERY = `    
PREFIX a5: <https://a5geo.org/>
PREFIX hzb: <https://resource.geosphere.at/hzb/>

SELECT ?cell (<https://geosphere.at/fetchGeoZarr>(?cell, '{"time":{"Range":{"start":"2025-09-01T00:00:00Z","end":"2025-12-01T00:00:00Z"}}}', 'RR') AS ?cellValue)
WHERE {
    hzb:2-370-87-25-0-0-0-0-0 a5:hasCell ?cell .
}`;

type SparqlTerm =
	| { type: "uri"; value: string }
	| { type: "bnode"; value: string }
	| { type: "literal"; value: string; datatype?: string; "xml:lang"?: string };

type SparqlBinding = Record<string, SparqlTerm>;

interface SparqlJsonResult {
	head: {
		vars: string[];
	};
	results: {
		bindings: SparqlBinding[];
	};
}

function parseTerm(raw: string): SparqlTerm {
	if (typeof raw !== "string") {
		return { type: "literal", value: String(raw) };
	}

	// IRI in angle brackets: <https://...>
	if (raw.startsWith("<") && raw.endsWith(">")) {
		return {
			type: "uri",
			value: raw.slice(1, -1),
		};
	}

	// Blank node: _:b0
	if (raw.startsWith("_:")) {
		return {
			type: "bnode",
			value: raw.slice(2),
		};
	}

	// Typed literal: "123"^^<http://www.w3.org/2001/XMLSchema#integer>
	const typedMatch = raw.match(/^"(.*)"\^\^<(.+)>$/);
	if (typedMatch) {
		return {
			type: "literal",
			value: unescapeLiteral(typedMatch[1]),
			datatype: typedMatch[2],
		};
	}

	// Language-tagged literal: "hello"@en
	const langMatch = raw.match(/^"(.*)"@([a-zA-Z-]+)$/);
	if (langMatch) {
		return {
			type: "literal",
			value: unescapeLiteral(langMatch[1]),
			"xml:lang": langMatch[2],
		};
	}

	// Plain quoted literal: "hello"
	const plainMatch = raw.match(/^"(.*)"$/);
	if (plainMatch) {
		return {
			type: "literal",
			value: unescapeLiteral(plainMatch[1]),
		};
	}

	// Fallback for unquoted literal values
	return {
		type: "literal",
		value: raw,
	};
}

function unescapeLiteral(str: string) {
	return str
		.replace(/\\"/g, '"')
		.replace(/\\n/g, "\n")
		.replace(/\\r/g, "\r")
		.replace(/\\t/g, "\t")
		.replace(/\\\\/g, "\\");
}

function toSparqlJson(result: { variables: never[]; solutions: never[] }) {
	const vars = result.variables ?? [];
	const solutions = result.solutions ?? [];

	return {
		head: {
			vars,
		},
		results: {
			bindings: solutions.map((solution) => {
				const binding: Record<string, SparqlTerm> = {};
				vars.forEach((varName, index) => {
					const rawValue = solution[index];
					// Unbound variables in a solution row are omitted in SPARQL JSON
					if (rawValue !== undefined && rawValue !== null && rawValue !== "") {
						binding[varName] = parseTerm(rawValue);
					}
				});
				return binding;
			}),
		},
	};
}

function clearYasrTable(yasr: {
	setResponse: (response: unknown, duration?: number) => void;
}) {
	yasr.setResponse({
		head: { vars: [] },
		results: { bindings: [] },
	});
}

const SparqlEditor = () => {
	const yasqeRef = useRef<HTMLDivElement | null>(null);
	const yasrRef = useRef<HTMLDivElement | null>(null);

	useEffect(() => {
		if (!yasqeRef.current || !yasrRef.current) return;

		yasqeRef.current.innerHTML = "";
		yasrRef.current.innerHTML = "";

		const yasr = new Yasr(yasrRef.current, {
			defaultPlugin: "Table",
		});

		const yasqe = new Yasqe(yasqeRef.current, {
			requestConfig: { endpoint: "" },
			showShareButton: false,
			showMapButton: false,
			showFullscreenButton: false,
			showSnippetsBar: false,
			value: DEFAULT_QUERY,
			persistenceId: null,
		});

		yasqe.query = async () => {
			const query = yasqe.getValue();
			const start = performance.now();
			clearYasrTable(yasr);

			try {
				getRdfFusionClient()
					.then((client) => client.query(query, 1000))
					.then((result) => {
						const duration = Math.round(performance.now() - start);
						const formatted = toSparqlJson(result);
						yasr.setResponse(formatted, duration);
					})
					.catch(() => {});
			} catch (err) {
				console.log("error");
				yasr.setResponse({
					error: err instanceof Error ? err.message : String(err),
				});
			}
		};

		return () => {};
	}, []);

	return (
		<div style={{ display: "flex", flexDirection: "column", gap: "1rem" }}>
			<div ref={yasqeRef} />
			<div ref={yasrRef} />
		</div>
	);
};

export default SparqlEditor;
