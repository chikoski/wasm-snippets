import {
  bigInt,
  bulkMemory,
  exceptions,
  exceptionsFinal,
  extendedConst,
  gc,
  jsStringBuiltins,
  jspi,
  memory64,
  multiMemory,
  multiValue,
  mutableGlobals,
  referenceTypes,
  relaxedSimd,
  saturatedFloatToInt,
  signExtensions,
  simd,
  sourcePhaseImports,
  streamingCompilation,
  tailCall,
  threads,
  typeReflection,
  typedFunctionReferences,
  wideArithmetic,
} from "wasm-feature-detect";

const checks = {
  bigInt,
  bulkMemory,
  exceptions,
  exceptionsFinal,
  extendedConst,
  gc,
  jsStringBuiltins,
  jspi,
  memory64,
  multiMemory,
  multiValue,
  mutableGlobals,
  referenceTypes,
  relaxedSimd,
  saturatedFloatToInt,
  signExtensions,
  simd,
  sourcePhaseImports,
  streamingCompilation,
  tailCall,
  threads,
  typeReflection,
  typedFunctionReferences,
  wideArithmetic,
};

const results = {};
for (const [name, fn] of Object.entries(checks)) {
  results[name] = await fn();
}

console.log(JSON.stringify(results, null, 2));
