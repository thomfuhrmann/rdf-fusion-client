"use client";

import TablePlugin from "@matdata/yasgui-table-plugin";
import Yasqe from "@matdata/yasqe";
import Yasr from "@matdata/yasr";
import { useEffect, useRef } from "react";

import "@matdata/yasqe/build/yasqe.min.css";
import "@matdata/yasr/build/yasr.min.css";
import "@matdata/yasgui-table-plugin/dist/yasgui-table-plugin.min.css";

Yasr.registerPlugin("Table", TablePlugin);

const sparqlJson = {
	head: {
		vars: ["subject", "label", "count"],
	},
	results: {
		bindings: [
			{
				subject: {
					type: "uri",
					value: "https://example.org/resource/1",
				},
				label: {
					type: "literal",
					value: "Granite",
					"xml:lang": "en",
				},
				count: {
					type: "literal",
					value: "42",
					datatype: "http://www.w3.org/2001/XMLSchema#integer",
				},
			},
			{
				subject: {
					type: "uri",
					value: "https://example.org/resource/1",
				},
				label: {
					type: "literal",
					value: "Iron",
					"xml:lang": "en",
				},
				count: {
					type: "literal",
					value: "45",
					datatype: "http://www.w3.org/2001/XMLSchema#integer",
				},
			},
		],
	},
};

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
		});

		async function onExecute(query: string) {
			void query;
			return sparqlJson;
		}

		yasqe.query = async () => {
			const sparql = yasqe.getValue();
			const start = performance.now();

			try {
				const result = await onExecute(sparql);
				const duration = Math.round(performance.now() - start);

				yasr.setResponse(result, duration);
			} catch (err) {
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
