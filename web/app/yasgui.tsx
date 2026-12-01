import Yasqe from "@matdata/yasqe";
import Yasr from "@matdata/yasr";
import { useEffect, useRef } from "react";
import "@matdata/yasqe/build/yasqe.min.css";
import "@matdata/yasr/build/yasr.min.css";

interface SparqlEditorProps {
	initialQuery?: string;
	onExecute: (sparql: string) => Promise<string | object>;
}

export function SparqlEditor({ initialQuery, onExecute }: SparqlEditorProps) {
	const yasqeRef = useRef<HTMLDivElement | null>(null);
	const yasrRef = useRef<HTMLDivElement | null>(null);

	useEffect(() => {
		if (!yasqeRef.current || !yasrRef.current) return;

		const yasr = new Yasr(yasrRef.current);

		const yasqe = new Yasqe(yasqeRef.current, {
			// Prevent YASQE from saving/restoring endpoint URLs or firing default HTTP requests
			requestConfig: { endpoint: "" },
		});

		if (initialQuery) {
			yasqe.setValue(initialQuery);
		}

		// Override YASQE's query execution function directly
		yasqe.query = async () => {
			const sparql = yasqe.getValue();
			const start = performance.now();

			try {
				const response = await onExecute(sparql);
				const duration = Math.round(performance.now() - start);
				yasr.setResponse(response, duration);
			} catch (err) {
				yasr.setResponse({
					error: err instanceof Error ? err.message : String(err),
				});
			}
		};

		return () => {
			yasqeRef.current?.replaceChildren();
			yasrRef.current?.replaceChildren();
		};
	}, [initialQuery, onExecute]);

	return (
		<div style={{ display: "flex", flexDirection: "column", gap: "1rem" }}>
			<div ref={yasqeRef} />
			<div ref={yasrRef} />
		</div>
	);
}
