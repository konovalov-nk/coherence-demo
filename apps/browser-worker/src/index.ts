type ExecutePlanMessage = {
  runId: string;
  planId: string;
  runtime: "browser";
};

function main(): void {
  const msg: ExecutePlanMessage = {
    runId: "RUN-DEMO",
    planId: "PLAN-DEMO",
    runtime: "browser",
  };

  process.stdout.write(
    JSON.stringify(
      {
        event: "worker_started",
        payload: msg,
      },
      null,
      2,
    ) + "\n",
  );
}

main();
