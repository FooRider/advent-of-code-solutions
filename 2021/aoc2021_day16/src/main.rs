type evaluation_type = u64;

#[derive(Debug)]
struct Packet {
    version: u8,
    packet_type: u8,
    payload: Payload
}

#[derive(Debug)]
enum Payload {
    Literal(Vec<u8>),
    Packets(Vec<Packet>)
}

fn main() {
    //let input = "D2FE28";
    //let input = "38006F45291200";
    //let input = "EE00D40C823060";
    //let input = "8A004A801A8002F478";
    //let input = "620080001611562C8802118E34";
    //let input = "C0015000016115A2E0802F182340";
    //let input = "A0016C880162017C3686B18A3D4780";
    //let input = "C200B40A82";
    //let input = "04005AC33890";
    //let input = "880086C3E88112";
    //let input = "CE00C43D881120";
    //let input = "D8005AC2A8F0";
    //let input = "F600BC2D8F";
    //let input = "9C005AC2F8F0";
    //let input = "9C0141080250320F1802104A08";
    let input = include_str!("../input.txt");

    let bit_stream: Vec<u8> = input.chars().flat_map(|ch| to_bits(&ch)).collect();
    let mut cursor: usize = 0;
    let (root_packet, _encoded_length) = parse_packet(&bit_stream, cursor);

    //println!("{:?}", root_packet);
    let part1 = version_sum(&root_packet);
    println!("Part 1:\t{part1}");

    let part2 = evaulate_packet(&root_packet);
    println!("Part 2:\t{part2}");

    // let packet_version = parse_number(&bit_stream, cursor, 3);
    // cursor += 3;
    // println!("version:\t{packet_version}");
    //
    // let packet_type = parse_number(&bit_stream, cursor, 3);
    // cursor += 3;
    // println!("type1:\t\t{packet_type}");
    //
    // let (literal, encoded_length) = read_literal(&bit_stream, cursor);
    // cursor += encoded_length;
    // println!("literal:\t{:?}", literal);
}

fn evaulate_packet(packet: &Packet) -> evaluation_type {
    let x =
    match packet {
        Packet { packet_type: 4, payload: Payload::Literal(bits), version: _ } => parse_number(bits, 0, bits.len()),
        Packet { packet_type: packet_type, payload: Payload::Packets(sub_packets), version: _ } => {
            let evaluated: Vec<evaluation_type> = sub_packets.iter().map(|p| evaulate_packet(p)).collect();
            match packet_type {
                0 => evaluated.iter().sum(),
                1 => evaluated.iter().fold(1u64, |acc, p| acc * p),
                2 => *evaluated.iter().min().unwrap(),
                3 => *evaluated.iter().max().unwrap(),
                5 => if evaluated[0] > evaluated[1] { 1 as evaluation_type } else { 0 as evaluation_type },
                6 => if evaluated[0] < evaluated[1] { 1 as evaluation_type } else { 0 as evaluation_type },
                7 => if evaluated[0] == evaluated[1] { 1 as evaluation_type } else { 0 as evaluation_type },
                _ => panic!()
            }
        },
        _ => panic!()
    };
    x
}

fn parse_packet(bit_stream: &Vec<u8>, cursor: usize) -> (Packet, usize) {
    //println!("Parsing packet from position {cursor}");
    let mut cursor = cursor;

    let packet_version = parse_number(&bit_stream, cursor, 3)  as u8;
    cursor += 3;

    let packet_type = parse_number(&bit_stream, cursor, 3) as u8;
    cursor += 3;

    if (packet_type == 4) {
        let (literal, encoded_length) = read_literal(&bit_stream, cursor);
        cursor += encoded_length;

        return (
            Packet {
                version: packet_version,
                packet_type: packet_type,
                payload: Payload::Literal(literal)
            },
            3 + 3 + encoded_length);
    } else {
        let mut sub_packets: Vec<Packet> = Vec::new();
        let mut content_encoded_length: usize = 0;

        let length_type_id = parse_number(&bit_stream, cursor, 1) as u8;
        cursor += 1;
        content_encoded_length += 1;

        if (length_type_id == 0) {
            let sub_packet_encoded_length = parse_number(&bit_stream, cursor, 15);
            cursor += 15;
            content_encoded_length += 15;

            let sub_packets_end_position = cursor + sub_packet_encoded_length as usize;

            while (cursor < sub_packets_end_position) {
                let (packet, encoded_length) = parse_packet(&bit_stream, cursor);
                cursor += encoded_length;
                content_encoded_length += encoded_length;
                sub_packets.push(packet);
            }
        } else {
            let sub_packet_count = parse_number(&bit_stream, cursor, 11);
            cursor += 11;
            content_encoded_length += 11;

            for _ in 0..sub_packet_count {
                let (packet, encoded_length) = parse_packet(&bit_stream, cursor);
                cursor += encoded_length;
                content_encoded_length += encoded_length;
                sub_packets.push(packet);
            }
        }

        return (
            Packet {
                version: packet_version,
                packet_type: packet_type,
                payload: Payload::Packets(sub_packets)
            },
            3 + 3 + content_encoded_length);
    }
}

fn version_sum(packet: &Packet) -> evaluation_type {
    packet.version as evaluation_type + match packet.payload {
        Payload::Literal(_) => { 0 }
        Payload::Packets(ref sub_packets) => { sub_packets.iter().map(|p| version_sum(p)).sum() }
    }
}

fn parse_number(input: &Vec<u8>, cursor: usize, length: usize) -> evaluation_type {
    let mut result: evaluation_type = 0;
    for i in 0..length {
        result |= (input[cursor + i] as evaluation_type) << (length - 1 - i);
    }
    result
}

fn read_literal(input: &Vec<u8>, cursor: usize) -> (Vec<u8>, usize) {
    let mut length: usize = 0;
    let mut cursor = cursor;

    let mut read_next = input[cursor] == 1;
    let mut data: Vec<u8> = input[(cursor+1)..=(cursor+4)].iter().map(|x| *x).collect();
    cursor += 5;
    length += 5;
    while read_next {
        read_next = input[cursor] == 1;
        for i in (cursor+1)..=(cursor+4) {
            data.push(input[i]);
        }
        cursor += 5;
        length += 5;
    }

    (data, length)
}

fn to_bits(ch: &char) -> Vec<u8> {
    let bin = match ch {
        ch if *ch >= '0' && *ch <= '9' => (*ch as u8) - ('0' as u8),
        ch if *ch >= 'A' && *ch <= 'F' => (*ch as u8 + 10) - ('A' as u8),
        _ => panic!("Invalid char")
    };
    vec![
        (bin >> 3) & 1,
        (bin >> 2) & 1,
        (bin >> 1) & 1,
        bin & 1
    ]
}
