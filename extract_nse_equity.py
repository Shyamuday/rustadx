#!/usr/bin/env python3
import json
import re

def extract_nse_equity_tokens():
    # Read the TypeScript file
    with open('/Users/shyam/Desktop/pro/src/config/all_equity_tokens.ts', 'r') as f:
        content = f.read()
    
    # Extract the allEquityTokens object content
    # Find the start and end of the object
    start_pattern = r'export const allEquityTokens: Record<string, InstrumentToken> = \{'
    end_pattern = r'\};'
    
    start_match = re.search(start_pattern, content)
    if not start_match:
        print("Could not find allEquityTokens object")
        return
    
    # Find the end of the object
    start_pos = start_match.end()
    brace_count = 0
    end_pos = start_pos
    
    for i, char in enumerate(content[start_pos:], start_pos):
        if char == '{':
            brace_count += 1
        elif char == '}':
            brace_count -= 1
            if brace_count == 0:
                end_pos = i + 1
                break
    
    # Extract the object content
    object_content = content[start_pos:end_pos]
    
    # Parse the TypeScript object to extract tokens
    nse_equity_tokens = []
    
    # Use regex to find all token objects
    token_pattern = r'"([^"]+)":\s*\{[^}]*"exchange":\s*"NSE"[^}]*"instrumentType":\s*"EQ"[^}]*\}'
    
    for match in re.finditer(token_pattern, object_content, re.DOTALL):
        token_block = match.group(0)
        
        # Extract individual fields
        symbol_match = re.search(r'"symbol":\s*"([^"]+)"', token_block)
        token_match = re.search(r'"instrumentToken":\s*(\d+)', token_block)
        name_match = re.search(r'"name":\s*"([^"]+)"', token_block)
        lot_size_match = re.search(r'"lotSize":\s*(\d+)', token_block)
        tick_size_match = re.search(r'"tickSize":\s*([\d.]+)', token_block)
        
        if symbol_match and token_match and name_match:
            token_data = {
                "symbol": symbol_match.group(1),
                "instrumentToken": int(token_match.group(1)),
                "exchange": "NSE",
                "tradingsymbol": symbol_match.group(1),
                "name": name_match.group(1),
                "lotSize": int(lot_size_match.group(1)) if lot_size_match else 1,
                "tickSize": float(tick_size_match.group(1)) if tick_size_match else 0.01,
                "instrumentType": "EQ"
            }
            nse_equity_tokens.append(token_data)
    
    # Sort by symbol for better organization
    nse_equity_tokens.sort(key=lambda x: x['symbol'])
    
    # Write to JSON file
    with open('all_nse_equity_tokens.json', 'w') as f:
        json.dump(nse_equity_tokens, f, indent=2)
    
    print(f"✅ Extracted {len(nse_equity_tokens)} NSE equity tokens")
    print(f"📁 Saved to: all_nse_equity_tokens.json")
    
    # Show first few tokens as preview
    print("\n📋 Preview (first 5 tokens):")
    for i, token in enumerate(nse_equity_tokens[:5]):
        print(f"  {i+1}. {token['symbol']} ({token['instrumentToken']}) - {token['name']}")

if __name__ == "__main__":
    extract_nse_equity_tokens()
