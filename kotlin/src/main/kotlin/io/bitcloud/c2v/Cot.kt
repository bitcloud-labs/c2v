package io.bitcloud.c2v

import org.w3c.dom.Element
import org.w3c.dom.Document
import javax.xml.parsers.DocumentBuilderFactory
import java.io.ByteArrayInputStream

class CotException(msg: String) : Exception(msg)

/** Hardened CoT XML reader: no DTD/DOCTYPE/external entities, 64 KiB cap (§3.2.1). */
object Cot {
    const val MAX_COT_BYTES = 64 * 1024

    fun parse(xml: ByteArray): Document {
        if (xml.size > MAX_COT_BYTES) throw CotException("too large")
        val head = String(xml, Charsets.UTF_8)
        if (head.contains("<!DOCTYPE") || head.contains("<!ENTITY")) throw CotException("doctype")
        val f = DocumentBuilderFactory.newInstance()
        f.setFeature("http://apache.org/xml/features/disallow-doctype-decl", true)
        f.setFeature("http://xml.org/sax/features/external-general-entities", false)
        f.setFeature("http://xml.org/sax/features/external-parameter-entities", false)
        f.isNamespaceAware = false
        f.isExpandEntityReferences = false
        val doc = f.newDocumentBuilder().parse(ByteArrayInputStream(xml))
        doc.documentElement.normalize()
        return doc
    }

    fun elements(parent: Element, tag: String): List<Element> {
        val out = ArrayList<Element>()
        val kids = parent.childNodes
        for (i in 0 until kids.length) {
            val n = kids.item(i)
            if (n is Element && localName(n) == tag) out.add(n)
        }
        return out
    }

    fun descendants(doc: Document, tag: String): List<Element> {
        val nl = doc.getElementsByTagName("*")
        val out = ArrayList<Element>()
        for (i in 0 until nl.length) {
            val n = nl.item(i)
            if (n is Element && localName(n) == tag) out.add(n)
        }
        return out
    }

    fun localName(e: Element): String = e.tagName.substringAfterLast(':')
}
